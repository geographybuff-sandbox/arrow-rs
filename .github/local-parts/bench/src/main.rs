// Throwaway: time of Decoder::serialize for rows as structs and as maps. ns per row, best and median of 60 rounds.
use arrow_json::ReaderBuilder;
use arrow_schema::{DataType, Field, Fields, Schema};
use serde::Serialize;
use std::{collections::BTreeMap, hint::black_box, sync::Arc, time::Instant};
const N: usize = 20_000;
#[derive(Serialize, Clone)]
struct One { a: i32 }
#[derive(Serialize, Clone)]
struct TwentyEightCharacterNames { a: i32 }
#[derive(Serialize, Clone)]
#[serde(rename = "$serde_json::private::Numbex")]
struct SameLength { a: i32 }
#[derive(Serialize, Clone)]
struct Six { a: i64, b: f64, c: i32, d: &'static str, e: String, f: bool }
#[derive(Serialize, Clone)]
struct Nested { p: Six, q: Six, r: Vec<One> }
fn six(i: usize) -> Six { Six { a: i as i64 * 7919, b: i as f64 * 0.37, c: i as i32, d: "constant", e: format!("row {i}"), f: i % 3 == 0 } }
fn f(n: &str, t: DataType) -> Field { Field::new(n, t, true) }
fn run<R: Serialize>(name: &str, schema: Fields, rows: &[R]) {
    if std::env::var("CASE").is_ok_and(|c| c != name) { return; }
    let rounds = std::env::var("ROUNDS").map_or(70, |r| r.parse().unwrap());
    let s = Arc::new(Schema::new(schema));
    let mut t: Vec<f64> = (0..rounds).map(|_| {
        let mut d = ReaderBuilder::new(s.clone()).with_batch_size(N).build_decoder().unwrap();
        let t = Instant::now();
        d.serialize(black_box(rows)).unwrap();
        let e = t.elapsed().as_nanos() as f64 / rows.len() as f64;
        black_box(&d);
        e
    }).skip(10).collect();
    t.sort_by(f64::total_cmp);
    if t.len() > 1 { println!("{name} {:.2} {:.2}", t[0], t[t.len() / 2]); }
}
fn main() {
    let a: Fields = vec![f("a", DataType::Int32)].into();
    let sf: Fields = vec![f("a", DataType::Int64), f("b", DataType::Float64), f("c", DataType::Int32), f("d", DataType::Utf8), f("e", DataType::Utf8), f("f", DataType::Boolean)].into();
    let st = DataType::Struct(sf.clone());
    let nf: Fields = vec![f("p", st.clone()), f("q", st), f("r", DataType::new_list(DataType::Struct(a.clone()), true))].into();
    let one: Vec<_> = (0..N).map(|i| One { a: i as i32 }).collect();
    run("struct_1_field", a.clone(), &one);
    let ints: Vec<i64> = (0..N as i64).collect();
    run("plain_i64", vec![f("a", DataType::Int64)].into(), &ints);
    let o: Vec<_> = (0..N).map(|i| TwentyEightCharacterNames { a: i as i32 }).collect();
    run("struct_1_field_long_name", a.clone(), &o);
    let o: Vec<_> = (0..N).map(|i| SameLength { a: i as i32 }).collect();
    run("struct_1_field_same_length_name", a.clone(), &o);
    let s6: Vec<_> = (0..N).map(six).collect();
    run("struct_6_fields", sf.clone(), &s6);
    let ns: Vec<_> = (0..N).map(|i| Nested { p: six(i), q: six(i + 1), r: vec![One { a: 1 }; 4] }).collect();
    run("nested_7_structs", nf, &ns);
    let m: Vec<BTreeMap<&str, i32>> = (0..N).map(|i| BTreeMap::from([("a", i as i32)])).collect();
    run("map_1_entry", a, &m);
    let v: Vec<serde_json::Value> = s6.iter().map(|x| serde_json::to_value(x).unwrap()).collect();
    run("map_6_json_value", sf, &v);
}
