//! The order of the keys of a JSON file the author keeps by hand. The file is hers: when a choice in
//! Settings rewrites it, its keys stay where she put them, at every level, and a key that is new goes at
//! the end of its object. (Parsed into a plain `Map` the keys come out in alphabetical order.)

use std::fmt;

use serde::de::{self, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::ser::{SerializeMap, SerializeSeq};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

/// The keys of a JSON text in the order they were written, and those of the objects inside them.
#[derive(Default)]
struct Shape(Vec<(String, Shape)>);

impl Shape {
    fn of(&self, key: &str) -> Option<&Shape> {
        self.0
            .iter()
            .find_map(|(name, shape)| (name == key).then_some(shape))
    }
}

struct ShapeVisitor;

impl<'de> Visitor<'de> for ShapeVisitor {
    type Value = Shape;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("any JSON value")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Shape, A::Error> {
        let mut keys = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            keys.push((key, map.next_value::<Shape>()?));
        }
        Ok(Shape(keys))
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Shape, A::Error> {
        while seq.next_element::<IgnoredAny>()?.is_some() {}
        Ok(Shape::default())
    }

    fn visit_bool<E: de::Error>(self, _: bool) -> Result<Shape, E> {
        Ok(Shape::default())
    }

    fn visit_i64<E: de::Error>(self, _: i64) -> Result<Shape, E> {
        Ok(Shape::default())
    }

    fn visit_u64<E: de::Error>(self, _: u64) -> Result<Shape, E> {
        Ok(Shape::default())
    }

    fn visit_f64<E: de::Error>(self, _: f64) -> Result<Shape, E> {
        Ok(Shape::default())
    }

    fn visit_str<E: de::Error>(self, _: &str) -> Result<Shape, E> {
        Ok(Shape::default())
    }

    fn visit_unit<E: de::Error>(self) -> Result<Shape, E> {
        Ok(Shape::default())
    }
}

impl<'de> Deserialize<'de> for Shape {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ShapeVisitor)
    }
}

/// A value that serializes its objects with the keys of `shape` first, in its order.
struct Ordered<'a> {
    value: &'a Value,
    shape: Option<&'a Shape>,
}

impl Serialize for Ordered<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.value {
            Value::Object(map) => {
                let mut out = serializer.serialize_map(Some(map.len()))?;
                for key in keys_in_order(map, self.shape) {
                    let entry = Ordered {
                        value: &map[key],
                        shape: self.shape.and_then(|shape| shape.of(key)),
                    };
                    out.serialize_entry(key, &entry)?;
                }
                out.end()
            }
            Value::Array(items) => {
                let mut out = serializer.serialize_seq(Some(items.len()))?;
                for value in items {
                    out.serialize_element(&Ordered { value, shape: None })?;
                }
                out.end()
            }
            other => other.serialize(serializer),
        }
    }
}

/// The keys of `map`: those `shape` knew first, in its order, then the new ones.
fn keys_in_order<'a>(map: &'a Map<String, Value>, shape: Option<&Shape>) -> Vec<&'a String> {
    let known: Vec<&String> = shape
        .into_iter()
        .flat_map(|shape| shape.0.iter())
        .filter_map(|(key, _)| map.get_key_value(key).map(|(key, _)| key))
        .collect();
    let new = map.keys().filter(|key| !known.contains(key));
    known.iter().copied().chain(new).collect()
}

/// The pretty text of `data`, with its keys in the order `held` (the text the file holds now) had them.
pub(super) fn pretty(data: &Map<String, Value>, held: Option<&str>) -> serde_json::Result<String> {
    let shape = held.and_then(|text| serde_json::from_str::<Shape>(text).ok());
    let value = Value::Object(data.clone());
    serde_json::to_string_pretty(&Ordered {
        value: &value,
        shape: shape.as_ref(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(text: &str) -> Map<String, Value> {
        serde_json::from_str(text).unwrap_or_default()
    }

    #[test]
    fn the_keys_stay_where_the_author_put_them_and_the_new_ones_come_last() {
        let held = r#"{"version":1,"models":{"review":"codex","chat":{"model":"opus","effort":"high"},"scene":"opus"},"notes":["x"],"caps":{"turns":3}}"#;
        let mut changed = data(held);
        if let Some(Value::Object(models)) = changed.get_mut("models") {
            models.remove("chat");
            models.insert(
                "chat".into(),
                serde_json::json!({"effort":"low","model":"haiku"}),
            );
            models.insert("close".into(), Value::from("sonnet"));
        }
        let text = pretty(&changed, Some(held)).unwrap_or_default();
        let at = |needle: &str| text.find(needle).unwrap_or(usize::MAX);
        assert!(at("\"version\"") < at("\"models\"") && at("\"models\"") < at("\"notes\""));
        assert!(at("\"notes\"") < at("\"caps\""), "{text}");
        assert!(at("\"review\"") < at("\"chat\"") && at("\"chat\"") < at("\"scene\""));
        assert!(
            at("\"scene\"") < at("\"close\""),
            "a new key goes last: {text}"
        );
        assert!(
            at("\"model\": \"haiku\"") < at("\"effort\": \"low\""),
            "{text}"
        );
    }

    #[test]
    fn without_a_file_the_keys_come_in_the_usual_order() {
        let text = pretty(&data(r#"{"version":1,"models":{}}"#), None).unwrap_or_default();
        assert!(text.find("models") < text.find("version"));
    }
}
