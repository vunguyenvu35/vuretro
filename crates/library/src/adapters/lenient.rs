//! Reading a record whose file is damaged in places: what can be understood is kept, only the bad
//! part takes its default (SEC-AUDIT-1.3, rules R2 and R5). Works from the type, names no field.
use serde::{de::DeserializeOwned, Serialize};
use serde_json::{Map, Value};

/// What a file held that was not understood.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub(super) struct Found {
    /// Values of a wrong kind, each left out.
    pub bad: usize,
    /// Fields this version does not know, ignored: a newer version wrote them.
    pub unknown: usize,
}

/// Reads one record. A missing field takes its default and is not counted. `None`: `raw` is not a
/// record at all, or has fields but none that we know.
pub(super) fn read<T: Serialize + DeserializeOwned + Default>(raw: &Value) -> (Option<T>, Found) {
    if let Ok(value) = T::deserialize(raw) {
        let unknown = unknown_in(raw, &value);
        return (Some(value), Found { bad: 0, unknown });
    }
    let not_a_record = (None, Found { bad: 1, unknown: 0 });
    let (Some(fields), Ok(Value::Object(defaults))) =
        (raw.as_object(), serde_json::to_value(T::default()))
    else {
        return not_a_record;
    };
    if !fields.is_empty() && !fields.keys().any(|k| defaults.contains_key(k)) {
        return not_a_record;
    }

    // each field is tried alone on a record of defaults, so one bad field cannot hide another
    let fits = |key: &str, value: Value| {
        let mut record = defaults.clone();
        record.insert(key.to_string(), value);
        T::deserialize(&Value::Object(record)).is_ok()
    };
    let mut good = Map::new();
    let mut bad = 0;
    for (key, value) in fields {
        let kept = if fits(key, value.clone()) {
            Some(value.clone())
        } else {
            let (rest, dropped) = without_bad_elements(value, |v| fits(key, v));
            bad += dropped;
            rest
        };
        if let Some(value) = kept {
            good.insert(key.clone(), value);
        }
    }
    let mut record = defaults;
    record.extend(good.clone());
    match T::deserialize(&Value::Object(record)) {
        Ok(value) => {
            let unknown = unknown_in(&Value::Object(good), &value);
            (Some(value), Found { bad, unknown })
        }
        Err(_) => not_a_record,
    }
}

/// A list or a map without the elements that do not fit, and how many those were. `None`: not even
/// the empty one fits (or it is neither), so the whole value is the one bad part.
fn without_bad_elements(value: &Value, fits: impl Fn(Value) -> bool) -> (Option<Value>, usize) {
    let (rest, dropped) = match value {
        Value::Array(all) if fits(Value::Array(vec![])) => {
            let rest: Vec<Value> = all
                .iter()
                .filter(|v| fits(Value::Array(vec![(*v).clone()])))
                .cloned()
                .collect();
            let dropped = all.len() - rest.len();
            (Value::Array(rest), dropped)
        }
        Value::Object(all) if fits(Value::Object(Map::new())) => {
            let rest: Map<String, Value> = all
                .iter()
                .filter(|(k, v)| {
                    let alone = [((*k).clone(), (*v).clone())];
                    fits(Value::Object(alone.into_iter().collect()))
                })
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            let dropped = all.len() - rest.len();
            (Value::Object(rest), dropped)
        }
        _ => return (None, 1),
    };
    if fits(rest.clone()) {
        (Some(rest), dropped)
    } else {
        (None, 1)
    }
}

/// The fields of `raw`, at any depth, that are gone when `value` is written back.
fn unknown_in<T: Serialize>(raw: &Value, value: &T) -> usize {
    fn count(raw: &Value, back: &Value) -> usize {
        match (raw, back) {
            (Value::Object(raw), Value::Object(back)) => raw
                .iter()
                .map(|(k, v)| back.get(k).map_or(1, |b| count(v, b)))
                .sum(),
            (Value::Array(raw), Value::Array(back)) => {
                raw.iter().zip(back).map(|(r, b)| count(r, b)).sum()
            }
            _ => 0,
        }
    }
    serde_json::to_value(value).map_or(0, |back| count(raw, &back))
}
