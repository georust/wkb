# Changes

## Unreleased

- Return an error instead of panicking when a point inside a `MultiPoint` has the EWKB SRID flag set.
- Read each point in a `MultiPoint` using its own byte order instead of the parent's, fixing mixed-endian `MultiPoint` coordinates (#112).
- Read each line string in a `MultiLineString` and each polygon in a `MultiPolygon` using its own byte order instead of the parent's. Previously a child with a different byte order than its parent failed to parse (#116).
- Write an empty exterior ring for a polygon that has interior rings but no exterior ring. Previously the writer wrote `numRings = 0` followed by the interior rings, which readers parsed as `POLYGON EMPTY` with trailing data (#100).
- Write the `numPoints` field for the ring of a `Rect`, and always write a `Rect` as a 2D polygon. Previously the writer wrote `numRings = 1` followed directly by the coordinates, which readers could not parse, and labelled a 3D `Rect` as `PolygonZ` while writing 2D coordinates (#101).
- Count the ring's `numPoints` field in `triangle_wkb_size`. Previously the size was 4 bytes smaller than the bytes written (#102).
- Store the parsed children of `MultiLineString`, `MultiPolygon` and `GeometryCollection` in a boxed slice instead of a `Vec`, shrinking each of these structs from 48 to 40 bytes (#107).
- Store the point count of `reader::LineString`, `reader::LinearRing` and `reader::MultiPoint` as a `u32`, shrinking each by 8 bytes on 64-bit platforms.
- Reject geometry type codes 8 and above, such as a Triangle (17), when reading. Previously the type was read as `code & 0x7`, so these codes parsed as another type: a Triangle as a Point (#104).
- Read coordinates faster: `reader::Coord::new` is now inlined, and header and count fields are read straight from the buffer instead of through a `Cursor`. Previously every coordinate read was a function call from other crates; reading every coordinate of a polygon now takes about half the time (#110).

## 0.9.3 - 2026-10-14

- Avoid stack overflow and huge allocations on malformed WKB by capping GeometryCollection nesting depth and bounding collection pre-allocation to the remaining buffer size (#93).
- Use `WkbType` variants instead of magic numbers in invalid WKB tests (#94)
- Replace removed `doc_auto_cfg` feature with `doc_cfg` (#96)
- Remove deprecated `core::f64::NAN` (#97)

## 0.9.2 - 2025-11-21

- Set up trusted publishing for crates.io (#89)
- Expose APIs for accessing the underlying WKB buffer. (#85, #88)
- Making structs for individual geometry types public. (#85)
- Make hyperlinks in README clickable (#92)

## 0.9.1 - 2025-09-24

- Don't panic when parsing invalid WKB (#74).
- Fix CI by removing georust container & fix clippy lint (#78)
- Remove trait wrappers to work around Rust 1.90 compiler regression (#77)
- Add lint warning for missing docs #80
- Remove unnecessary `unwrap`s #79
- Expose `Dimension` publicly #82

## 0.9.0 - 2025-05-14

- **BREAKING**: Standardize capitalization of `Wkb` in the codebase.
  - `WKBResult` is now `WkbResult`.
  - `WKBError` is now `WkbError`.
- **BREAKING**: Bump to geo-traits 0.3.
- **BREAKING**: Change the signature of writer functions to accept a `WriterOptions` object instead of `Endianness`. This allows a future update to write an SRID value without requiring a breaking change in the future.
- Expose `GeometryType` and `Dimension` from parsed `Wkb` object (#65).
- Expose `wkb::reader::Wkb` type through public API.
- Ensure correct dimension when writing `Rect` to WKB. (#67)
- Make lifetime annotations of `Wkb` more permissive. (#59)
- Define associated types as references for geo-traits implementations of MultiLineString, Polygon and MultiPolygon to avoid creating unnecessary copies. (#61)
- Make lifetime annotations of specialized `GeometryTrait` implementations more permissive. (#63)

## 0.8.0 - 2024-12-03

- As of this version the `wkb` crate is an entirely new implementation of reading/writing WKB. Previous versions of the `wkb` crate were published from https://github.com/amandasaurus/rust-wkb.

