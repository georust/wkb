//! Read every coordinate of a geometry through the `geo-traits` accessors.

use criterion::{criterion_group, criterion_main, BenchmarkId, Throughput};
use geo_traits::{
    CoordTrait, GeometryTrait, GeometryType, LineStringTrait, MultiPointTrait, PointTrait,
    PolygonTrait,
};
use std::fmt::Write;
use std::hint::black_box;
use std::str::FromStr;
use wkb::writer::WriteOptions;
use wkb::Endianness;
use wkt::Wkt;

/// All geometries have the same number of coordinates, so their timings can be compared.
const NUM_COORDS: usize = 10_000;
const COORDS_PER_RING: usize = 10;

fn coord_list(range: std::ops::Range<usize>, has_z: bool) -> String {
    let mut out = String::from("(");
    for i in range.clone() {
        if i != range.start {
            out.push(',');
        }
        let t = i as f64;
        write!(out, "{} {}", 180.0 * t.sin(), 90.0 * (t * 0.7).cos()).unwrap();
        if has_z {
            write!(out, " {t}").unwrap();
        }
    }
    out.push(')');
    out
}

fn line_string_wkt(has_z: bool) -> String {
    let tag = if has_z { "LINESTRING Z" } else { "LINESTRING" };
    format!("{tag} {}", coord_list(0..NUM_COORDS, has_z))
}

fn polygon_wkt(has_z: bool) -> String {
    let tag = if has_z { "POLYGON Z" } else { "POLYGON" };
    let rings: Vec<_> = (0..NUM_COORDS)
        .step_by(COORDS_PER_RING)
        .map(|start| coord_list(start..start + COORDS_PER_RING, has_z))
        .collect();
    format!("{tag} ({})", rings.join(","))
}

fn multi_point_wkt(has_z: bool) -> String {
    let tag = if has_z { "MULTIPOINT Z" } else { "MULTIPOINT" };
    format!("{tag} {}", coord_list(0..NUM_COORDS, has_z))
}

fn to_wkb(wkt: &str, endianness: Endianness) -> Vec<u8> {
    let geom = Wkt::<f64>::from_str(wkt).unwrap();
    let mut buffer = Vec::new();
    wkb::writer::write_geometry(&mut buffer, &geom, &WriteOptions { endianness }).unwrap();
    buffer
}

/// `[min_x, min_y, max_x, max_y]`
type Bounds = [f64; 4];

const EMPTY: Bounds = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];

// The inlining of these functions is fixed. Otherwise it can change along with the reader's code, and
// then the timings of loops that the reader's change doesn't touch move too.
#[inline(always)]
fn extend(bounds: Bounds, coord: impl CoordTrait<T = f64>) -> Bounds {
    let (x, y) = (coord.x(), coord.y());
    [
        bounds[0].min(x),
        bounds[1].min(y),
        bounds[2].max(x),
        bounds[3].max(y),
    ]
}

#[inline(never)]
fn line_string_bounds(line: &impl LineStringTrait<T = f64>) -> Bounds {
    let mut bounds = EMPTY;
    for coord in line.coords() {
        bounds = extend(bounds, coord);
    }
    bounds
}

#[inline(never)]
fn polygon_bounds(polygon: &impl PolygonTrait<T = f64>) -> Bounds {
    let mut bounds = EMPTY;
    for ring in polygon.exterior().into_iter().chain(polygon.interiors()) {
        for coord in ring.coords() {
            bounds = extend(bounds, coord);
        }
    }
    bounds
}

#[inline(never)]
fn multi_point_bounds(points: &impl MultiPointTrait<T = f64>) -> Bounds {
    let mut bounds = EMPTY;
    for point in points.points() {
        if let Some(coord) = point.coord() {
            bounds = extend(bounds, coord);
        }
    }
    bounds
}

fn bench_bounds(c: &mut criterion::Criterion) {
    let mut group = c.benchmark_group("bounds");
    group.throughput(Throughput::Elements(NUM_COORDS as u64));

    for (dim, has_z) in [("xy", false), ("xyz", true)] {
        for (order, endianness) in [
            ("le", Endianness::LittleEndian),
            ("be", Endianness::BigEndian),
        ] {
            for (name, wkt) in [
                ("line string", line_string_wkt(has_z)),
                ("polygon", polygon_wkt(has_z)),
                ("multi point", multi_point_wkt(has_z)),
            ] {
                let buffer = to_wkb(&wkt, endianness);
                let geom = wkb::reader::read_wkb(&buffer).unwrap();
                let id = BenchmarkId::new(name, format!("{dim} {order}"));
                match geom.as_type() {
                    GeometryType::LineString(line) => group.bench_function(id, |b| {
                        b.iter(|| line_string_bounds(black_box(line)));
                    }),
                    GeometryType::Polygon(polygon) => group.bench_function(id, |b| {
                        b.iter(|| polygon_bounds(black_box(polygon)));
                    }),
                    GeometryType::MultiPoint(points) => group.bench_function(id, |b| {
                        b.iter(|| multi_point_bounds(black_box(points)));
                    }),
                    _ => unreachable!(),
                };
            }
        }
    }
    group.finish();
}

criterion_group!(benches, bench_bounds);
criterion_main!(benches);
