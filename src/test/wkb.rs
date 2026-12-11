use geo_traits::to_geo::ToGeoGeometry;
use geo_traits::{
    CoordTrait, Dimensions, GeometryTrait, LineStringTrait, MultiLineStringTrait, MultiPointTrait,
    MultiPolygonTrait, PointTrait, PolygonTrait,
};
use geo_types::{line_string, polygon, Geometry};

use crate::reader::read_wkb;
use crate::writer::{
    polygon_wkb_size, rect_wkb_size, triangle_wkb_size, write_geometry, write_geometry_collection,
    write_line_string, write_multi_line_string, write_multi_point, write_multi_polygon,
    write_point, write_polygon, write_rect, write_triangle, WriteOptions,
};
use crate::Endianness;

use super::data::*;

#[test]
fn round_trip_point() {
    let orig = point_2d();
    let mut buf = Vec::new();
    write_point(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Point(orig), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_point(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Point(orig), retour.to_geometry());
}

#[test]
fn round_trip_line_string() {
    let orig = linestring_2d();

    let mut buf = Vec::new();
    write_line_string(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::LineString(orig.clone()), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_line_string(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::LineString(orig), retour.to_geometry());
}

#[test]
fn round_trip_polygon() {
    let orig = polygon_2d();

    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Polygon(orig.clone()), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Polygon(orig), retour.to_geometry());
}

#[test]
fn round_trip_polygon_with_interior() {
    let orig = polygon_2d_with_interior();

    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Polygon(orig.clone()), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Polygon(orig), retour.to_geometry());
}

#[test]
fn round_trip_polygon_empty() {
    let orig = polygon_2d_empty();

    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    // Byte order, geometry type and numRings = 0
    assert_eq!(buf, [1, 3, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(buf.len(), polygon_wkb_size(&orig));

    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::Polygon(orig), retour.to_geometry());
}

#[test]
fn round_trip_polygon_empty_exterior_with_interior() {
    let orig = polygon_2d_empty_exterior_with_interior();

    for endianness in [Endianness::LittleEndian, Endianness::BigEndian] {
        let mut buf = Vec::new();
        write_polygon(&mut buf, &orig, &WriteOptions { endianness }).unwrap();
        assert_eq!(buf.len(), polygon_wkb_size(&orig));

        let retour = read_wkb(&buf).unwrap();
        assert_eq!(Geometry::Polygon(orig.clone()), retour.to_geometry());
    }
}

#[test]
fn round_trip_rect() {
    let orig = rect_2d();
    let expected = polygon![
        (x: 0., y: 1.),
        (x: 0., y: 3.),
        (x: 2., y: 3.),
        (x: 2., y: 1.),
        (x: 0., y: 1.),
    ];

    for endianness in [Endianness::LittleEndian, Endianness::BigEndian] {
        let mut buf = Vec::new();
        write_rect(&mut buf, &orig, &WriteOptions { endianness }).unwrap();
        assert_eq!(buf.len(), rect_wkb_size(&orig));

        let retour = read_wkb(&buf).unwrap();
        assert_eq!(retour.buf().len(), buf.len());
        assert_eq!(Geometry::Polygon(expected.clone()), retour.to_geometry());
    }
}

#[test]
fn rect_3d_writes_xy() {
    let orig = rect_3d();
    let expected = polygon![
        (x: 0., y: 1.),
        (x: 0., y: 3.),
        (x: 2., y: 3.),
        (x: 2., y: 1.),
        (x: 0., y: 1.),
    ];

    for endianness in [Endianness::LittleEndian, Endianness::BigEndian] {
        let mut buf = Vec::new();
        write_rect(&mut buf, &orig, &WriteOptions { endianness }).unwrap();
        assert_eq!(buf.len(), rect_wkb_size(&orig));

        let retour = read_wkb(&buf).unwrap();
        assert_eq!(retour.buf().len(), buf.len());
        assert_eq!(retour.dim(), Dimensions::Xy);
        assert_eq!(Geometry::Polygon(expected.clone()), retour.to_geometry());
    }
}

#[test]
fn round_trip_triangle() {
    let orig = triangle_2d();
    let expected = orig.to_polygon();

    for endianness in [Endianness::LittleEndian, Endianness::BigEndian] {
        let mut buf = Vec::new();
        write_triangle(&mut buf, &orig, &WriteOptions { endianness }).unwrap();
        assert_eq!(buf.len(), triangle_wkb_size(&orig));

        let retour = read_wkb(&buf).unwrap();
        assert_eq!(retour.buf().len(), buf.len());
        assert_eq!(Geometry::Polygon(expected.clone()), retour.to_geometry());
    }
}

#[test]
fn round_trip_multi_point() {
    let orig = multi_point_2d();

    let mut buf = Vec::new();
    write_multi_point(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::MultiPoint(orig.clone()), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_multi_point(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::MultiPoint(orig), retour.to_geometry());
}

/// WKB type codes of the multi geometries.
const MULTI_POINT: u32 = 4;
const MULTI_LINE_STRING: u32 = 5;
const MULTI_POLYGON: u32 = 6;
/// Added to a 2D type code for its ISO WKB Z variant, e.g. 1005 = `MultiLineString Z`.
const Z: u32 = 1000;

/// Push `value` to `buf` in `byte_order`.
fn push_u32(buf: &mut Vec<u8>, byte_order: Endianness, value: u32) {
    match byte_order {
        Endianness::BigEndian => buf.extend_from_slice(&value.to_be_bytes()),
        Endianness::LittleEndian => buf.extend_from_slice(&value.to_le_bytes()),
    }
}

/// Write a multi geometry header in `parent_byte_order`, followed by `children`, each of which
/// carries its own byte order.
fn mixed_endian_multi(
    parent_byte_order: Endianness,
    type_code: u32,
    children: &[Vec<u8>],
) -> Vec<u8> {
    let mut buf = vec![parent_byte_order.into()];
    push_u32(&mut buf, parent_byte_order, type_code);
    push_u32(&mut buf, parent_byte_order, children.len() as u32);
    for child in children {
        buf.extend_from_slice(child);
    }
    buf
}

/// The other byte order.
fn flip(byte_order: Endianness) -> Endianness {
    match byte_order {
        Endianness::BigEndian => Endianness::LittleEndian,
        Endianness::LittleEndian => Endianness::BigEndian,
    }
}

#[test]
fn read_mixed_endian_multi_point() {
    for (parent_byte_order, child_byte_order) in [
        (Endianness::LittleEndian, Endianness::BigEndian),
        (Endianness::BigEndian, Endianness::LittleEndian),
    ] {
        let mut child = Vec::new();
        write_point(
            &mut child,
            &geo_types::Point::new(1.0, 2.0),
            &WriteOptions {
                endianness: child_byte_order,
            },
        )
        .unwrap();
        let buf = mixed_endian_multi(parent_byte_order, MULTI_POINT, &[child]);

        let wkb = read_wkb(&buf).unwrap();
        let geo_traits::GeometryType::MultiPoint(multi_point) = wkb.as_type() else {
            panic!("Expected MultiPoint");
        };
        let point = multi_point.point(0).unwrap();
        assert_eq!(point.byte_order(), child_byte_order);
        let coord = point.coord().unwrap();
        assert_eq!((coord.x(), coord.y()), (1.0, 2.0));

        assert_eq!(
            wkb.to_geometry(),
            Geometry::MultiPoint(geo_types::MultiPoint::new(vec![geo_types::Point::new(
                1.0, 2.0,
            )]))
        );
    }
}

#[test]
fn read_mixed_endian_multi_line_string() {
    // Children of different lengths, so that a wrong offset for the next child shows.
    let line_strings = [
        linestring_2d(),
        line_string![(x: 5., y: 6.), (x: 7., y: 8.), (x: 9., y: 10.)],
        linestring_2d(),
    ];
    for parent_byte_order in [Endianness::LittleEndian, Endianness::BigEndian] {
        // One child, and three children whose byte order alternates, starting with the other one.
        for count in [1, 3] {
            let child_byte_orders: Vec<_> = (0..count)
                .map(|i| {
                    if i % 2 == 0 {
                        flip(parent_byte_order)
                    } else {
                        parent_byte_order
                    }
                })
                .collect();
            let children: Vec<_> = line_strings
                .iter()
                .zip(&child_byte_orders)
                .map(|(line_string, &endianness)| {
                    let mut child = Vec::new();
                    write_line_string(&mut child, line_string, &WriteOptions { endianness })
                        .unwrap();
                    child
                })
                .collect();
            let buf = mixed_endian_multi(parent_byte_order, MULTI_LINE_STRING, &children);

            let wkb = read_wkb(&buf).unwrap();
            let geo_traits::GeometryType::MultiLineString(multi_line_string) = wkb.as_type() else {
                panic!("Expected MultiLineString");
            };
            for (i, &child_byte_order) in child_byte_orders.iter().enumerate() {
                let line_string = multi_line_string.line_string(i).unwrap();
                assert_eq!(line_string.byte_order(), child_byte_order);
            }
            assert_eq!(
                wkb.to_geometry(),
                Geometry::MultiLineString(geo_types::MultiLineString::new(
                    line_strings[..count].to_vec()
                ))
            );
        }
    }
}

#[test]
fn read_mixed_endian_multi_polygon() {
    // Children of different sizes, so that a wrong offset for the next child shows.
    let polygons = [
        polygon_2d_with_interior(),
        polygon_2d(),
        polygon_2d_with_interior(),
    ];
    for parent_byte_order in [Endianness::LittleEndian, Endianness::BigEndian] {
        // One child, and three children whose byte order alternates, starting with the other one.
        for count in [1, 3] {
            let child_byte_orders: Vec<_> = (0..count)
                .map(|i| {
                    if i % 2 == 0 {
                        flip(parent_byte_order)
                    } else {
                        parent_byte_order
                    }
                })
                .collect();
            let children: Vec<_> = polygons
                .iter()
                .zip(&child_byte_orders)
                .map(|(polygon, &endianness)| {
                    let mut child = Vec::new();
                    write_polygon(&mut child, polygon, &WriteOptions { endianness }).unwrap();
                    child
                })
                .collect();
            let buf = mixed_endian_multi(parent_byte_order, MULTI_POLYGON, &children);

            let wkb = read_wkb(&buf).unwrap();
            let geo_traits::GeometryType::MultiPolygon(multi_polygon) = wkb.as_type() else {
                panic!("Expected MultiPolygon");
            };
            for (i, &child_byte_order) in child_byte_orders.iter().enumerate() {
                // A ring has no byte order of its own: it uses its polygon's.
                let polygon = multi_polygon.polygon(i).unwrap();
                assert_eq!(polygon.exterior().unwrap().byte_order(), child_byte_order);
                for interior in polygon.interiors() {
                    assert_eq!(interior.byte_order(), child_byte_order);
                }
            }
            assert_eq!(
                wkb.to_geometry(),
                Geometry::MultiPolygon(geo_types::MultiPolygon::new(polygons[..count].to_vec()))
            );
        }
    }
}

#[test]
fn read_mixed_endian_multi_line_string_z() {
    // Built by hand: the writer takes its dimension from the geometry, and geo-types is 2D only.
    let line_strings: [Vec<[f64; 3]>; 3] = [
        vec![[1., 2., 3.], [4., 5., 6.]],
        vec![[7., 8., 9.], [10., 11., 12.], [13., 14., 15.]],
        vec![[16., 17., 18.], [19., 20., 21.]],
    ];
    for parent_byte_order in [Endianness::LittleEndian, Endianness::BigEndian] {
        let child_byte_orders = [
            flip(parent_byte_order),
            parent_byte_order,
            flip(parent_byte_order),
        ];
        let children: Vec<_> = line_strings
            .iter()
            .zip(child_byte_orders)
            .map(|(coords, byte_order)| {
                // A `LineString Z`: byte order, type 1002, number of points, then x, y, z each.
                let mut child = vec![byte_order.into()];
                push_u32(&mut child, byte_order, 2 + Z);
                push_u32(&mut child, byte_order, coords.len() as u32);
                for value in coords.iter().flatten() {
                    match byte_order {
                        Endianness::BigEndian => child.extend_from_slice(&value.to_be_bytes()),
                        Endianness::LittleEndian => child.extend_from_slice(&value.to_le_bytes()),
                    }
                }
                child
            })
            .collect();
        let buf = mixed_endian_multi(parent_byte_order, MULTI_LINE_STRING + Z, &children);

        let wkb = read_wkb(&buf).unwrap();
        assert_eq!(wkb.dim(), Dimensions::Xyz);
        let geo_traits::GeometryType::MultiLineString(multi_line_string) = wkb.as_type() else {
            panic!("Expected MultiLineString");
        };
        assert_eq!(multi_line_string.num_line_strings(), line_strings.len());
        for (i, (coords, byte_order)) in line_strings.iter().zip(child_byte_orders).enumerate() {
            let line_string = multi_line_string.line_string(i).unwrap();
            assert_eq!(line_string.byte_order(), byte_order);
            let read: Vec<[f64; 3]> = line_string
                .coords()
                .map(|coord| [coord.x(), coord.y(), coord.nth_or_panic(2)])
                .collect();
            assert_eq!(&read, coords);
        }
    }
}

#[test]
fn read_multi_point_with_child_srid() {
    // A MultiPoint holding one Point whose type code has the EWKB SRID flag set. This used to
    // panic in `Point::new` instead of returning an error.
    let mut buf = vec![Endianness::LittleEndian.into()];
    buf.extend_from_slice(&4_u32.to_le_bytes());
    buf.extend_from_slice(&1_u32.to_le_bytes());
    buf.push(Endianness::LittleEndian.into());
    buf.extend_from_slice(&0x2000_0001_u32.to_le_bytes());
    buf.extend_from_slice(&1.0_f64.to_le_bytes());
    buf.extend_from_slice(&2.0_f64.to_le_bytes());

    assert!(read_wkb(&buf).is_err());
}

#[test]
fn round_trip_multi_line_string() {
    let orig = multi_line_string_2d();

    let mut buf = Vec::new();
    write_multi_line_string(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(
        Geometry::MultiLineString(orig.clone()),
        retour.to_geometry()
    );

    // Big endian
    let mut buf = Vec::new();
    write_multi_line_string(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::MultiLineString(orig), retour.to_geometry());
}

#[test]
fn round_trip_multi_polygon() {
    let orig = multi_polygon_2d();

    let mut buf = Vec::new();
    write_multi_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::MultiPolygon(orig.clone()), retour.to_geometry());

    // Big endian
    let mut buf = Vec::new();
    write_multi_polygon(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::MultiPolygon(orig), retour.to_geometry());
}

#[test]
fn round_trip_geometry_collection() {
    let orig = geometry_collection_2d();

    let mut buf = Vec::new();
    write_geometry_collection(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(
        Geometry::GeometryCollection(orig.clone()),
        retour.to_geometry()
    );

    // Big endian
    let mut buf = Vec::new();
    write_geometry_collection(
        &mut buf,
        &orig,
        &WriteOptions {
            endianness: Endianness::BigEndian,
        },
    )
    .unwrap();
    let retour = read_wkb(&buf).unwrap();
    assert_eq!(Geometry::GeometryCollection(orig), retour.to_geometry());
}

#[test]
fn wkb_point_coord() {
    let p = point_2d();
    let mut buf = Vec::new();
    write_point(
        &mut buf,
        &p,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let wkb = read_wkb(&buf).unwrap();
    let geo_traits::GeometryType::Point(point) = wkb.as_type() else {
        panic!("Expected Point");
    };
    let coord_slice = point.coord_slice();
    let x = f64::from_le_bytes(coord_slice[0..8].try_into().unwrap());
    let y = f64::from_le_bytes(coord_slice[8..16].try_into().unwrap());
    assert_eq!(x, 0.0);
    assert_eq!(y, 1.0);
    let coord = point.coord().unwrap();
    assert_eq!(coord.x(), x);
    assert_eq!(coord.y(), y);
}

#[test]
fn wkb_linestring_coords() {
    let ls = linestring_2d();
    let mut buf = Vec::new();
    write_line_string(
        &mut buf,
        &ls,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let wkb = read_wkb(&buf).unwrap();
    let geo_traits::GeometryType::LineString(line_string) = wkb.as_type() else {
        panic!("Expected LineString");
    };
    let coord_slice = line_string.coords_slice();
    assert_eq!(coord_slice.len(), 32);
    let x0 = f64::from_le_bytes(coord_slice[0..8].try_into().unwrap());
    let y0 = f64::from_le_bytes(coord_slice[8..16].try_into().unwrap());
    let x1 = f64::from_le_bytes(coord_slice[16..24].try_into().unwrap());
    let y1 = f64::from_le_bytes(coord_slice[24..32].try_into().unwrap());
    assert_eq!(x0, 0.0);
    assert_eq!(y0, 1.0);
    assert_eq!(x1, 1.0);
    assert_eq!(y1, 2.0);
    let coord0 = line_string.coord(0).unwrap();
    let coord1 = line_string.coord(1).unwrap();
    assert_eq!(coord0.x(), x0);
    assert_eq!(coord0.y(), y0);
    assert_eq!(coord1.x(), x1);
    assert_eq!(coord1.y(), y1);
}

#[test]
fn wkb_polygon_coords() {
    let poly = polygon_2d();
    let mut buf = Vec::new();
    write_polygon(
        &mut buf,
        &poly,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();
    let wkb = read_wkb(&buf).unwrap();
    let geo_traits::GeometryType::Polygon(polygon) = wkb.as_type() else {
        panic!("Expected Polygon");
    };
    let exterior = polygon.exterior().unwrap();
    let coord_slice = exterior.coords_slice();
    assert_eq!(coord_slice.len(), 8 * 2 * exterior.num_coords());
    for (k, coord) in exterior.coords().enumerate() {
        let x = f64::from_le_bytes(coord_slice[16 * k..16 * k + 8].try_into().unwrap());
        let y = f64::from_le_bytes(coord_slice[16 * k + 8..16 * k + 16].try_into().unwrap());
        assert_eq!(x, coord.x());
        assert_eq!(y, coord.y());
        let coord = exterior.coord(k).unwrap();
        assert_eq!(x, coord.x());
        assert_eq!(y, coord.y());
    }
}

#[test]
fn wkb_geo_traits_lifetime() {
    // WKB representation of a LineString with 2 points at (1.0, 2.0) and (3.0, 4.0)
    let buf = vec![
        0x01, // little endian
        0x02, 0x00, 0x00, 0x00, // type: LineString (2)
        0x02, 0x00, 0x00, 0x00, // 2 points
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x3F, // x: 1.0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, // y: 2.0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x3F, // x: 3.0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, // y: 4.0
    ];

    let coord;
    {
        let wkb = read_wkb(&buf).unwrap();
        let wkb_ref = &wkb;
        let wkb_ref_ref = &&wkb_ref;
        match wkb_ref_ref.as_type() {
            geo_traits::GeometryType::LineString(line_string) => {
                coord = line_string.coord(0);
            }
            _ => {
                panic!("Expected LineString");
            }
        }
    };

    assert!(coord.is_some());
    assert_eq!(coord.unwrap().x(), 1.0);
    assert_eq!(coord.unwrap().y(), 2.0);
}

#[test]
fn wkb_geo_traits_specialized_lifetime() {
    let buf = vec![
        0x01, // little endian
        0x01, 0x00, 0x00, 0x00, // type: Point (1)
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0xF0, 0x3F, // x: 1.0
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x40, // y: 2.0
    ];
    let coord = {
        let wkb = read_wkb(&buf).unwrap();
        let geo_traits::GeometryType::Point(point) = wkb.as_type() else {
            panic!("Expected Point");
        };

        let geo_traits::GeometryType::Point(point) = point.as_type() else {
            panic!("Expected Point");
        };

        point.coord()
    };

    assert!(coord.is_some());
    assert_eq!(coord.unwrap().x(), 1.0);
    assert_eq!(coord.unwrap().y(), 2.0);
}

fn test_wkb_buf_with_trailing_data(g: &Geometry) {
    let mut buf: Vec<u8> = Vec::new();
    write_geometry(
        &mut buf,
        g,
        &WriteOptions {
            endianness: Endianness::LittleEndian,
        },
    )
    .unwrap();

    let original_len = buf.len();
    buf.extend_from_slice(&[0xFF, 0xFF, 0xFF, 0xFF]);

    let wkb = read_wkb(&buf).unwrap();
    let trimmed_buf = wkb.buf();
    assert_eq!(trimmed_buf.len(), original_len);

    let wkb2 = read_wkb(trimmed_buf).unwrap();
    assert_eq!(*g, wkb2.to_geometry());
}

#[test]
fn wkb_point_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::Point(point_2d()));
}

#[test]
fn wkb_linestring_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::LineString(linestring_2d()));
}

#[test]
fn wkb_polygon_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::Polygon(polygon_2d()));
}

#[test]
fn wkb_polygon_with_interior_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::Polygon(polygon_2d_with_interior()));
}

#[test]
fn wkb_polygon_empty_exterior_with_interior_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::Polygon(polygon_2d_empty_exterior_with_interior()));
}

#[test]
fn wkb_multi_point_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::MultiPoint(multi_point_2d()));
}

#[test]
fn wkb_multi_line_string_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::MultiLineString(multi_line_string_2d()));
}

#[test]
fn wkb_multi_polygon_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::MultiPolygon(multi_polygon_2d()));
}

#[test]
fn wkb_geometry_collection_buf_with_trailing_data() {
    test_wkb_buf_with_trailing_data(&Geometry::GeometryCollection(geometry_collection_2d()));
}
