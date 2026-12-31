// text decoder on this checkout, and a foreign type that uses serde_json's private struct name
use arrow_json::ReaderBuilder;
use arrow_schema::{DataType, Field, Schema, TimeUnit};
use serde::ser::{Serialize, SerializeStruct, Serializer};
use std::sync::Arc;
struct Fake(&'static [&'static str]);
impl Serialize for Fake {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        const T: &str = "$serde_json::private::Number";
        let mut s = s.serialize_struct(T, self.0.len())?;
        for (v, k) in self.0.iter().zip([T, "other"]) { s.serialize_field(k, v)?; }
        s.end()
    }
}
fn dec(t: &DataType, coerce: bool) -> arrow_json::reader::Decoder {
    let s = Arc::new(Schema::new(vec![Field::new("a", t.clone(), true)]));
    ReaderBuilder::new(s).with_coerce_primitive(coerce).build_decoder().unwrap()
}
fn main() {
    for (t, j) in [(DataType::Timestamp(TimeUnit::Second, None), r#"{"a": 1.234}"#), (DataType::Float16, r#"{"a": 1.0004882812509095}"#)] {
        let mut d = dec(&t, false);
        d.decode(j.as_bytes()).unwrap();
        println!("text {t} {j}: {:?}", d.flush().map(|b| b.unwrap().column(0).to_data().buffers()[0].as_slice().to_vec()));
    }
    for (t, c, v) in [(DataType::Int64, false, &["abc"][..]), (DataType::Utf8, false, &["12"]), (DataType::Utf8, true, &["abc"]), (DataType::Int64, false, &["1", "2"])] {
        let mut d = dec(&t, c);
        let r = d.serialize(&[std::collections::HashMap::from([("a", Fake(v))])]).and_then(|_| d.flush());
        println!("fake {v:?} as {t} coerce={c}: {:?}", r.map(|b| b.unwrap().column(0).clone()));
    }
}
