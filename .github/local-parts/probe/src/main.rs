use arrow_json::ReaderBuilder;
use arrow_schema::{DataType, Field, Schema, TimeUnit};
use serde_json::{from_str, Value};
use std::sync::Arc;
fn run(dt: DataType, row: &str) {
    let v: Value = from_str(row).unwrap();
    let s = Arc::new(Schema::new(vec![Field::new("a", dt.clone(), true)]));
    let mut d = ReaderBuilder::new(s).with_coerce_primitive(true).build_decoder().unwrap();
    let r = d.serialize(&[v]).and_then(|_| d.flush());
    match r {
        Ok(b) => println!("{dt} {row} => {}", arrow_cast::display::array_value_to_string(b.unwrap().column(0), 0).unwrap()),
        Err(e) => println!("{dt} {row} => ERR {e}"),
    }
}
// Statements in the pull request text that the nine rows do not cover
fn other(name: &str, dt: DataType, ignore: bool) {
    let v: Value = from_str(r#"{"a": 1}"#).unwrap();
    let s = Arc::new(Schema::new(vec![Field::new("a", dt, true)]));
    let mut d = ReaderBuilder::new(s).with_ignore_type_conflicts(ignore).build_decoder().unwrap();
    match d.serialize(&[v]).and_then(|_| d.flush()) {
        Ok(b) => println!("other: {name}: {:?}", arrow_cast::display::array_value_to_string(b.unwrap().column(0), 0).unwrap()),
        Err(e) => println!("other: {name}: error {e}"),
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("other") {
        let kv = |k, v| Field::new_struct("entries", vec![Field::new("keys", DataType::Utf8, false), Field::new("values", v, true)], k);
        other("1 in an Int64 column, with_ignore_type_conflicts", DataType::Int64, true);
        other("1 in a map column", DataType::Map(Arc::new(kv(false, DataType::Utf8)), false), false);
        other("1 in a string column, no coerce_primitive", DataType::Utf8, false);
        return;
    }
    run(DataType::Int64, r#"{"a": 1}"#);
    run(DataType::Float64, r#"{"a": 1.5}"#);
    run(DataType::Float64, r#"{"a": 1e3}"#);
    run(DataType::Decimal128(38, 10), r#"{"a": 1234567890123456789012345678.0123456789}"#);
    run(DataType::Utf8, r#"{"a": 1.50}"#);
    run(DataType::Utf8View, r#"{"a": 7}"#);
    run(DataType::Timestamp(TimeUnit::Second, None), r#"{"a": 1681319393}"#);
    run(DataType::new_list(DataType::Int32, true), r#"{"a": [1, 2, null]}"#);
    run(DataType::Struct(vec![Field::new("b", DataType::Int32, true)].into()), r#"{"a": {"b": 3}}"#);
}
