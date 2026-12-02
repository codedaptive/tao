//! `read_layers`: a layers rule's params, checked and read.

use super::LayersSpec;
use crate::ParamError;
use serde_json::{Map, Value};
use std::path::Path;

/// Reads `layers` (required: a non-empty list of folders, lowest first) and `place` (optional: a table from a folder
/// to a `layers` item), each folder relative to the rule file's folder and read as `folder_of` reads it. The first of
/// these, in this order, is `Bad`, naming the param and the item: a key other than `layers` and `place` (this reader
/// refuses them itself); `layers` missing; `layers` not a non-empty list of strings; an item not plain; an item
/// given twice; `place` not a table of strings; a key not plain; a key given twice or equal to a `layers` item; a
/// value that is not a `layers` item. It reads no disk, so a folder that does not exist is no refusal.
pub(crate) fn read_layers(params: &Map<String, Value>) -> Result<LayersSpec, ParamError> {
    if let Some(other) = params.keys().find(|key| !matches!(key.as_str(), "layers" | "place")) {
        return Err(bad(other, &format!("`{other}` is not a param of the layers check, which takes layers and place")));
    }
    let layers = layers_of(params.get("layers").ok_or_else(|| bad("layers", "the layers check needs it"))?)?;
    let place = match params.get("place") {
        Some(value) => place_of(value, &layers)?,
        None => Vec::new(),
    };
    Ok(LayersSpec { layers, place })
}

fn layers_of(value: &Value) -> Result<Vec<String>, ParamError> {
    let items = value
        .as_array()
        .filter(|list| !list.is_empty())
        .and_then(|list| list.iter().map(Value::as_str).collect::<Option<Vec<_>>>())
        .ok_or_else(|| bad("layers", "must be a non-empty list of folders"))?;
    let folders = items.iter().map(|item| plain("layers", item)).collect::<Result<Vec<_>, _>>()?;
    once("layers", &items, &folders, &[])?;
    Ok(folders)
}

fn place_of(value: &Value, layers: &[String]) -> Result<Vec<(String, usize)>, ParamError> {
    let table = value
        .as_object()
        .and_then(|table| table.iter().map(|(key, to)| to.as_str().map(|to| (key.as_str(), to))).collect::<Option<Vec<_>>>())
        .ok_or_else(|| bad("place", "must be a table from a folder to a layers item"))?;
    let keys: Vec<&str> = table.iter().map(|(key, _)| *key).collect();
    let folders = keys.iter().map(|key| plain("place", key)).collect::<Result<Vec<_>, _>>()?;
    once("place", &keys, &folders, layers)?;
    folders
        .into_iter()
        .zip(table)
        .map(|(folder, (key, to))| match layers.iter().position(|layer| *layer == folder_of(to)) {
            Some(at) => Ok((folder, at)),
            None => Err(bad("place", &format!("`{to}`, the place of `{key}`, is not a layers item"))),
        })
        .collect()
}

/// `item` read by `folder_of`, or `Bad` when it is not written plainly: absolute, holding a glob character, with an
/// empty or `..` part, or empty once read. A folder of `.` parts alone (`.`, `./`) reads as empty and is refused: it
/// would name the rule file's folder itself, which `layer_of` cannot place.
fn plain(name: &str, item: &str) -> Result<String, ParamError> {
    let folder = folder_of(item);
    let why = if folder.is_empty() {
        "is empty"
    } else if item.starts_with(['/', '\\']) || Path::new(item).is_absolute() {
        "is absolute"
    } else if folder.contains(['*', '?', '[', ']', '{', '}']) {
        "holds a glob character"
    } else if folder.split('/').any(|part| part.is_empty() || part == "..") {
        "has an empty or `..` part"
    } else {
        return Ok(folder);
    };
    Err(bad(name, &format!("`{item}` {why}: write each folder plainly, relative to the rule file's folder")))
}

/// `Bad` for the first of `folders` that is in `taken` or earlier in `folders`, naming its `items` text.
fn once(name: &str, items: &[&str], folders: &[String], taken: &[String]) -> Result<(), ParamError> {
    for (at, folder) in folders.iter().enumerate() {
        if taken.contains(folder) || folders[..at].contains(folder) {
            return Err(bad(name, &format!("`{}` is given twice", items[at])));
        }
    }
    Ok(())
}

/// `item` with one trailing `/` and every `.` part dropped (`./libs/` reads as `libs`, `a/./b` as `a/b`), since
/// `layer_of` compares folders as text and `./libs` names the same folder as `libs`.
fn folder_of(item: &str) -> String {
    let item = item.strip_suffix('/').unwrap_or(item);
    item.split('/').filter(|part| *part != ".").collect::<Vec<_>>().join("/")
}

fn bad(name: &str, why: &str) -> ParamError {
    ParamError::Bad { name: name.to_string(), why: why.to_string() }
}
