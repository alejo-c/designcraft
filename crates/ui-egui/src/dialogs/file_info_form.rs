use std::collections::BTreeMap;

use craft_theme::variant::Tone;
use craft_ui_panels::sections::GroupBox;
use craft_ui_widgets::buttons::Button;
use craft_ui_widgets::choice::{Checkbox, Segmented};
use craft_ui_widgets::contract::{Bind, Entry, Gap, Pad, Props as _, Scroll, Show as _, ShowContainer as _, Sizing};
use craft_ui_widgets::display::{Divider, Shade, Text};
use craft_ui_widgets::form::FieldGroup;
use craft_ui_widgets::layout_components::{Row, Stack};
use craft_ui_widgets::pickers::Select;
use craft_ui_widgets::text::{NumberField, StepArrows, TextField};
use designcraft_doc::file_info::{
    CustomXmpProperty, CustomXmpValue, MetadataDate, is_valid_xml_ncname, now_iso_utc, parse_semicolon_list, validate_custom_info_key,
    validate_custom_namespace,
};
use egui::Ui;
use serde_json::{Map, Value, json};

use super::Dialog;
use super::frame_forms::{captioned, check, field, select};
use super::framework::{Form, body_room, section_list};
use crate::DesignApp;

pub(crate) const FILE_INFO: Form = Form::new(file_info).width(780.0).opens_at_width();

const SECTIONS: &[(&str, &str)] = &[
    ("basic", "Basic"),
    ("rights", "Rights & Licensing"),
    ("publishing", "Publishing & Scholarly"),
    ("dublinCore", "Dublin Core & XMP"),
    ("custom", "Custom Properties"),
    ("pdfOptions", "PDF Options"),
];

pub(super) const SCALAR_STRING_FIELDS: &[&str] = &[
    "documentTitle",
    "author",
    "description",
    "copyrightNotice",
    "copyrightInfoUrl",
    "creatorTool",
    "producer",
    "creationDate",
    "modificationDate",
    "usageTerms",
    "certificate",
    "freeToReadStartDate",
    "freeToReadEndDate",
    "publicationName",
    "aggregationType",
    "section",
    "doi",
    "url",
    "issn",
    "eIssn",
    "isbn",
    "volume",
    "issue",
    "startingPage",
    "endingPage",
    "publicationDate",
    "coverDisplayDate",
    "identifier",
    "source",
    "coverage",
    "baseUrl",
    "label",
    "nickname",
    "originalDocumentId",
    "versionId",
];

pub(super) const LIST_FIELDS: &[&str] = &["keywords", "languages", "owners", "publishers", "contributors", "relations", "types", "xmpIdentifiers"];

pub(super) const ENUM_FIELDS: &[&str] = &["trapped", "copyrightStatus", "pdfaExtensions", "rating"];

pub(super) const BOOL_FIELDS: &[&str] = &["freeToRead", "syncDcSubject"];

pub(super) const LANG_MAP_FIELDS: &[(&str, &str)] = &[
    ("titleLang", "titleLangRows"),
    ("descriptionLang", "descriptionLangRows"),
    ("rightsLang", "rightsLangRows"),
    ("usageTermsLang", "usageTermsLangRows"),
];

const LICENSE_PRESETS: &[(&str, &str, &str)] = &[
    ("", "Custom", ""),
    ("https://creativecommons.org/licenses/by/4.0/", "CC BY 4.0 (Attribution)", "copyrighted"),
    ("https://creativecommons.org/licenses/by-sa/4.0/", "CC BY-SA 4.0 (Attribution-ShareAlike)", "copyrighted"),
    ("https://creativecommons.org/licenses/by-nc/4.0/", "CC BY-NC 4.0 (Attribution-NonCommercial)", "copyrighted"),
    ("https://creativecommons.org/licenses/by-nc-sa/4.0/", "CC BY-NC-SA 4.0", "copyrighted"),
    ("https://creativecommons.org/licenses/by-nd/4.0/", "CC BY-ND 4.0 (Attribution-NoDerivatives)", "copyrighted"),
    ("https://creativecommons.org/licenses/by-nc-nd/4.0/", "CC BY-NC-ND 4.0", "copyrighted"),
    ("https://creativecommons.org/publicdomain/zero/1.0/", "CC0 1.0 (Public Domain)", "publicDomain"),
];

const AGGREGATION_TYPES: &[(&str, &str)] = &[
    ("", "Not Set"),
    ("journal", "Journal"),
    ("book", "Book"),
    ("magazine", "Magazine"),
    ("newspaper", "Newspaper"),
    ("catalog", "Catalog"),
    ("proceedings", "Proceedings"),
    ("report", "Report"),
    ("whitepaper", "Whitepaper"),
    ("newsletter", "Newsletter"),
    ("manual", "Manual"),
];

const RATING_OPTIONS: &[(&str, &str)] = &[
    ("", "Unrated"),
    ("-1", "Rejected (-1)"),
    ("0", "0 — No Stars"),
    ("1", "1 Star"),
    ("2", "2 Stars"),
    ("3", "3 Stars"),
    ("4", "4 Stars"),
    ("5", "5 Stars"),
];

const XMP_VALUE_KINDS: &[(&str, &str)] = &[
    ("text", "Text"),
    ("seq", "Ordered List (Seq)"),
    ("bag", "Unordered List (Bag)"),
    ("langAlt", "Localized Text (Lang Alt)"),
    ("bool", "Boolean"),
    ("integer", "Integer"),
    ("date", "Date"),
    ("url", "URL"),
];

const WIDE_CHARS: u16 = 40;
const MED_CHARS: u16 = 28;
const SHORT_CHARS: u16 = 14;

pub(super) fn seed_draft(cur: &Value, uid: Option<u64>) -> Map<String, Value> {
    let mut f = Map::new();
    f.insert("section".into(), json!("basic"));
    for &key in SCALAR_STRING_FIELDS {
        let v = cur.get(key).and_then(Value::as_str).unwrap_or_default().to_string();
        f.insert(key.into(), Value::String(v));
    }
    for &key in LIST_FIELDS {
        let joined = match cur.get(key) {
            Some(Value::Array(words)) => words.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; "),
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        };
        f.insert(key.into(), Value::String(joined));
    }
    let shown = f.get("keywords").cloned().unwrap_or_default();
    f.insert("keywordsShown".into(), shown);
    f.insert("keywordsStored".into(), cur.get("keywords").cloned().unwrap_or_else(|| json!([])));

    let trapped = match cur.get("trapped").and_then(Value::as_str) {
        Some("unset") | None => "",
        Some(s) => s,
    };
    f.insert("trapped".into(), json!(trapped));
    f.insert("copyrightStatus".into(), json!(cur.get("copyrightStatus").and_then(Value::as_str).unwrap_or("unknown")));
    f.insert("pdfaExtensions".into(), json!(cur.get("pdfaExtensions").and_then(Value::as_str).unwrap_or("auto")));
    let rating = match cur.get("rating") {
        Some(Value::Number(n)) => n.to_string(),
        Some(Value::String(s)) => s.clone(),
        _ => String::new(),
    };
    f.insert("rating".into(), Value::String(rating));

    f.insert("freeToRead".into(), json!(cur.get("freeToRead").and_then(Value::as_bool).unwrap_or(false)));
    f.insert("syncDcSubject".into(), json!(cur.get("syncDcSubject").and_then(Value::as_bool).unwrap_or(true)));

    for &(canonical, rows_key) in LANG_MAP_FIELDS {
        let rows: Vec<Value> = cur
            .get(canonical)
            .and_then(Value::as_object)
            .map(|m| m.iter().map(|(l, t)| json!({"lang": l, "text": t.as_str().unwrap_or_default()})).collect())
            .unwrap_or_default();
        f.insert(rows_key.into(), Value::Array(rows));
    }

    let custom_rows: Vec<Value> = cur
        .get("customProperties")
        .and_then(Value::as_object)
        .map(|m| m.iter().map(|(k, v)| json!({"key": k, "value": v.as_str().unwrap_or_default()})).collect())
        .unwrap_or_default();
    f.insert("customPropertyRows".into(), Value::Array(custom_rows));

    let ns_rows: Vec<Value> = cur
        .get("customNamespaces")
        .and_then(Value::as_object)
        .map(|m| m.iter().map(|(p, u)| json!({"prefix": p, "uri": u.as_str().unwrap_or_default()})).collect())
        .unwrap_or_default();
    f.insert("customNamespaceRows".into(), Value::Array(ns_rows));

    let xmp_rows: Vec<Value> = cur
        .get("xmpCustomProperties")
        .and_then(Value::as_array)
        .map(|arr| arr.iter().filter_map(|item| serde_json::from_value::<CustomXmpProperty>(item.clone()).ok()).map(xmp_prop_to_row).collect())
        .unwrap_or_default();
    f.insert("xmpCustomRows".into(), Value::Array(xmp_rows));

    f.insert("uid".into(), json!(uid));
    f
}

fn xmp_prop_to_row(prop: CustomXmpProperty) -> Value {
    let kind = prop.value.kind_id();
    let (text, bool_val, int_val) = match prop.value {
        CustomXmpValue::Text(s) | CustomXmpValue::Date(s) | CustomXmpValue::Url(s) => (s, false, 0),
        CustomXmpValue::Seq(items) | CustomXmpValue::Bag(items) => (items.join("; "), false, 0),
        CustomXmpValue::LangAlt(map) => {
            let joined = map.into_iter().map(|(l, v)| format!("{l}={v}")).collect::<Vec<_>>().join("; ");
            (joined, false, 0)
        }
        CustomXmpValue::Bool(b) => (String::new(), b, 0),
        CustomXmpValue::Integer(n) => (n.to_string(), false, n),
    };
    json!({
        "prefix": prop.prefix,
        "name": prop.name,
        "kind": kind,
        "text": text,
        "boolVal": bool_val,
        "intVal": int_val,
    })
}

pub(super) fn build_command_payload(d: &Dialog) -> Result<Map<String, Value>, String> {
    let mut p = Map::new();
    collect_scalar_and_list_fields(d, &mut p)?;
    collect_lang_maps(d, &mut p)?;
    collect_custom_props(d, &mut p)?;
    collect_custom_namespaces(d, &mut p)?;
    collect_xmp_custom_props(d, &mut p)?;
    Ok(p)
}

fn collect_scalar_and_list_fields(d: &Dialog, p: &mut Map<String, Value>) -> Result<(), String> {
    let keywords_edited = d.fields.get("keywordsShown").and_then(Value::as_str) != Some(d.s("keywords").as_str());
    let stored: Vec<String> = match d.fields.get("keywordsStored") {
        Some(Value::Array(words)) => words.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    for &key in SCALAR_STRING_FIELDS {
        if let Some(v) = d.fields.get(key) {
            p.insert(key.into(), v.clone());
        }
    }
    if let Some(v) = d.fields.get("authors") {
        p.insert("authors".into(), v.clone());
    }
    for &key in LIST_FIELDS {
        if !d.fields.contains_key(key) || (key == "keywords" && !keywords_edited) {
            continue;
        }
        let v = match d.fields.get(key) {
            Some(Value::String(s)) if key == "keywords" => json!(designcraft_doc::file_info::parse_keywords_keeping(s, &stored)),
            Some(Value::String(s)) => json!(parse_semicolon_list(s)),
            Some(v) => v.clone(),
            None => Value::Null,
        };
        p.insert(key.into(), v);
    }
    for &key in ENUM_FIELDS {
        let Some(v) = d.fields.get(key) else { continue };
        if key == "rating" {
            let val = match v {
                Value::String(s) if s.trim().is_empty() => Value::Null,
                Value::String(s) => json!(s.trim().parse::<i8>().map_err(|_| "Rating must be -1 or 0..=5".to_string())?),
                other => other.clone(),
            };
            p.insert(key.into(), val);
        } else {
            p.insert(key.into(), v.clone());
        }
    }
    for &key in BOOL_FIELDS {
        if let Some(v) = d.fields.get(key) {
            p.insert(key.into(), v.clone());
        }
    }
    Ok(())
}

fn collect_lang_maps(d: &Dialog, p: &mut Map<String, Value>) -> Result<(), String> {
    for &(canonical, rows_key) in LANG_MAP_FIELDS {
        if let Some(Value::Array(rows)) = d.fields.get(rows_key) {
            let mut map = Map::new();
            for row in rows {
                let lang = row.get("lang").and_then(Value::as_str).unwrap_or("").trim();
                let text = row.get("text").and_then(Value::as_str).unwrap_or("").trim();
                if lang.is_empty() && text.is_empty() {
                    continue;
                }
                if lang.is_empty() {
                    return Err(format!("Missing language code for translation \"{text}\""));
                }
                if !text.is_empty() {
                    map.insert(lang.to_string(), Value::String(text.to_string()));
                }
            }
            p.insert(canonical.into(), Value::Object(map));
        } else if let Some(v) = d.fields.get(canonical) {
            p.insert(canonical.into(), v.clone());
        }
    }
    Ok(())
}

fn collect_custom_props(d: &Dialog, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(Value::Array(rows)) = d.fields.get("customPropertyRows") {
        let mut map = Map::new();
        for row in rows {
            let key = row.get("key").and_then(Value::as_str).unwrap_or("").trim();
            let val = row.get("value").and_then(Value::as_str).unwrap_or("").trim();
            if key.is_empty() && val.is_empty() {
                continue;
            }
            validate_custom_info_key(key)?;
            if map.contains_key(key) {
                return Err(format!("Duplicate custom property key `{key}`"));
            }
            map.insert(key.to_string(), Value::String(val.to_string()));
        }
        p.insert("customProperties".into(), Value::Object(map));
    } else if let Some(v) = d.fields.get("customProperties") {
        p.insert("customProperties".into(), v.clone());
    }
    Ok(())
}

fn collect_custom_namespaces(d: &Dialog, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(Value::Array(rows)) = d.fields.get("customNamespaceRows") {
        let mut map = Map::new();
        for row in rows {
            let prefix = row.get("prefix").and_then(Value::as_str).unwrap_or("").trim();
            let uri = row.get("uri").and_then(Value::as_str).unwrap_or("").trim();
            if prefix.is_empty() && uri.is_empty() {
                continue;
            }
            validate_custom_namespace(prefix, uri)?;
            if map.contains_key(prefix) {
                return Err(format!("Duplicate namespace prefix `{prefix}`"));
            }
            map.insert(prefix.to_string(), Value::String(uri.to_string()));
        }
        p.insert("customNamespaces".into(), Value::Object(map));
    } else if let Some(v) = d.fields.get("customNamespaces") {
        p.insert("customNamespaces".into(), v.clone());
    }
    Ok(())
}

fn collect_xmp_custom_props(d: &Dialog, p: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(Value::Array(rows)) = d.fields.get("xmpCustomRows") {
        let mut props = Vec::new();
        for row in rows {
            let prefix = row.get("prefix").and_then(Value::as_str).unwrap_or("").trim();
            let name = row.get("name").and_then(Value::as_str).unwrap_or("").trim();
            let kind = row.get("kind").and_then(Value::as_str).unwrap_or("text");
            let text = row.get("text").and_then(Value::as_str).unwrap_or("").trim();
            let bool_val = row.get("boolVal").and_then(Value::as_bool).unwrap_or(false);
            let int_val = row.get("intVal").and_then(Value::as_i64).unwrap_or(0);
            if prefix.is_empty() && name.is_empty() && text.is_empty() {
                continue;
            }
            if prefix.is_empty() {
                return Err(format!("Select or enter a namespace prefix for custom XMP property `{name}`"));
            }
            if !is_valid_xml_ncname(name) {
                return Err(format!("Invalid custom XMP property name `{name}`: must be a valid XML NCName"));
            }
            let value = match kind {
                "seq" => CustomXmpValue::Seq(parse_semicolon_list(text)),
                "bag" => CustomXmpValue::Bag(parse_semicolon_list(text)),
                "langAlt" => CustomXmpValue::LangAlt(parse_lang_alt_inline(text)?),
                "bool" => CustomXmpValue::Bool(bool_val),
                "integer" => CustomXmpValue::Integer(int_val),
                "date" => {
                    MetadataDate::parse(text).map_err(|e| format!("`{prefix}:{name}`: {e}"))?;
                    CustomXmpValue::Date(text.to_string())
                }
                "url" => CustomXmpValue::Url(text.to_string()),
                _ => CustomXmpValue::Text(text.to_string()),
            };
            props.push(serde_json::to_value(CustomXmpProperty { prefix: prefix.to_string(), name: name.to_string(), value }).unwrap_or_default());
        }
        p.insert("xmpCustomProperties".into(), Value::Array(props));
    } else if let Some(v) = d.fields.get("xmpCustomProperties") {
        p.insert("xmpCustomProperties".into(), v.clone());
    }
    Ok(())
}

fn parse_lang_alt_inline(raw: &str) -> Result<BTreeMap<String, String>, String> {
    let mut map = BTreeMap::new();
    for entry in raw.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let Some((lang, val)) = entry.split_once('=') else {
            return Err(format!("Localized entry `{entry}` must use `lang=text` format (e.g. `en=Summary; es=Resumen`)"));
        };
        let lang = lang.trim();
        let val = val.trim();
        if lang.is_empty() || val.is_empty() {
            return Err(format!("Localized entry `{entry}` needs both language tag and text"));
        }
        map.insert(lang.to_string(), val.to_string());
    }
    Ok(map)
}

fn file_info(app: &mut DesignApp, ui: &mut Ui, d: &mut Dialog) -> Option<bool> {
    let lang = app.ui.language.clone();
    let tr = |s: &str| crate::i18n::tr(&lang, s).to_string();
    let before = d.fields.clone();

    let shown = d.s("section");
    let current = SECTIONS.iter().map(|(id, _)| *id).find(|id| *id == shown).unwrap_or("basic");

    Row::new().id_salt("file_info_form").fill_width().show(ui, |ui, _| {
        Stack::new().id_salt("file_info_sections").scroll(Scroll::vertical()).room_height(body_room(ui)).show(ui, |ui, _| {
            let captions: Vec<(&str, String)> = SECTIONS.iter().map(|(id, label)| (*id, tr(label))).collect();
            if let Some(next) = section_list(ui, "file_info", tr("File Info"), &captions, current) {
                d.fields.insert("section".into(), json!(next));
            }
        });
        Divider::vertical().show(ui);
        Stack::new()
            .id_salt(("file_info_pane", current))
            .fill_width()
            .scroll(Scroll::vertical())
            .room_height(body_room(ui))
            .pad(Pad::Control)
            .gap(Gap::Section)
            .show(ui, |ui, _| {
                match current {
                    "rights" => rights_section(ui, d, &lang),
                    "publishing" => publishing_section(ui, d, &lang),
                    "dublinCore" => dublin_core_section(ui, d, &lang),
                    "custom" => custom_section(ui, d, &lang),
                    "pdfOptions" => pdf_options_section(ui, d, &lang),
                    _ => basic_section(ui, d, &lang),
                }
                let err = d.s("error");
                if !err.is_empty() {
                    Text::new(err).tone(Tone::Bad).sizing(Sizing::FillWidth).show(ui);
                }
            });
    });

    if d.fields.iter().any(|(k, v)| k != "error" && k != "section" && before.get(k) != Some(v)) {
        d.fields.remove("error");
    }
    None
}

fn note(ui: &mut Ui, text: &str) {
    Text::new(text.to_owned()).shade(Shade::Muted).sizing(Sizing::FillWidth).show(ui);
}

fn text_input(ui: &mut Ui, d: &mut Dialog, key: &str, label: &str, chars: u16, placeholder: Option<&str>, enabled: bool) {
    let mut tf = TextField::new(label.to_owned(), Bind::given(d.s(key)))
        .width_chars(chars)
        .id_salt(("file_info_text", key))
        .limit(None::<usize>)
        .enabled(enabled);
    if let Some(hint) = placeholder {
        tf = tf.placeholder(hint.to_owned());
    }
    let out = tf.show(ui);
    if let Some(next) = out.events.landed().filter(|next| **next != d.s(key)).cloned() {
        d.fields.insert(key.into(), Value::String(next));
    }
}

fn multiline_input(ui: &mut Ui, d: &mut Dialog, key: &str, label: &str, lines: usize, chars: u16) {
    let out = TextField::new(label.to_owned(), Bind::given(d.s(key)))
        .lines(lines)
        .width_chars(chars)
        .limit(None::<usize>)
        .id_salt(("file_info_text", key))
        .show(ui);
    if let Some(next) = out.events.landed().filter(|next| **next != d.s(key)).cloned() {
        d.fields.insert(key.into(), Value::String(next));
    }
}

fn date_input(ui: &mut Ui, d: &mut Dialog, key: &str, label: &str, lang: &str, show_now: bool, enabled: bool) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();
    Row::new().id_salt(("file_info_date_row", key)).show(ui, |ui, _| {
        text_input(ui, d, key, label, 22, Some("YYYY-MM-DDTHH:MM:SSZ"), enabled);
        if show_now
            && let Some(now) = now_iso_utc()
            && Button::new(tr("Now")).id_salt(("file_info_now", key)).enabled(enabled).show(ui).clicked()
        {
            d.fields.insert(key.into(), Value::String(now));
        }
    });
    let current = d.s(key);
    let trimmed = current.trim();
    if !trimmed.is_empty()
        && let Err(err) = MetadataDate::parse(trimmed)
    {
        Text::new(err).tone(Tone::Bad).sizing(Sizing::FillWidth).show(ui);
    }
}

fn basic_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("Document"), None).id_salt("file_info_basic_doc").show(ui, |ui, _| {
        FieldGroup::new(tr("Document")).id_salt("file_info_basic_fields").show(ui, |ui, _| {
            field(ui, &tr("Document Title:"), "documentTitle", |ui| {
                text_input(ui, d, "documentTitle", &tr("Document Title:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Author:"), "author", |ui| {
                text_input(ui, d, "author", &tr("Author:"), WIDE_CHARS, Some("Jane Doe; John Smith"), true);
            });
            field(ui, &tr("Description:"), "description", |ui| {
                multiline_input(ui, d, "description", &tr("Description:"), 3, WIDE_CHARS);
            });
            field(ui, &tr("Keywords:"), "keywords", |ui| {
                text_input(ui, d, "keywords", &tr("Keywords:"), WIDE_CHARS, Some("keyword1; keyword2"), true);
            });
            field(ui, &tr("Languages:"), "languages", |ui| {
                text_input(ui, d, "languages", &tr("Languages:"), MED_CHARS, Some("en; es"), true);
            });
        });
        note(ui, &tr("Separate multiple authors and BCP 47 language tags with semicolons. The first language sets the PDF Catalog /Lang."));
    });

    GroupBox::new(tr("PDF Properties"), None).id_salt("file_info_pdf_props").show(ui, |ui, _| {
        FieldGroup::new(tr("PDF Properties")).id_salt("file_info_pdf_fields").show(ui, |ui, _| {
            field(ui, &tr("Creator Tool:"), "creatorTool", |ui| {
                text_input(ui, d, "creatorTool", &tr("Creator Tool:"), MED_CHARS, Some("DesignCraft"), true);
            });
            field(ui, &tr("Producer:"), "producer", |ui| {
                text_input(ui, d, "producer", &tr("Producer:"), MED_CHARS, Some("DesignCraft"), true);
            });
            field(ui, &tr("Creation Date:"), "creationDate", |ui| {
                date_input(ui, d, "creationDate", &tr("Creation Date:"), lang, true, true);
            });
            field(ui, &tr("Modification Date:"), "modificationDate", |ui| {
                date_input(ui, d, "modificationDate", &tr("Modification Date:"), lang, true, true);
            });
            field(ui, &tr("Trapped:"), "trapped", |ui| {
                let current = d.s("trapped");
                let entries = [
                    Entry::new(String::new(), tr("Not Set")),
                    Entry::new("true".to_owned(), tr("True")),
                    Entry::new("false".to_owned(), tr("False")),
                    Entry::new("unknown".to_owned(), tr("Unknown")),
                ];
                let out = Segmented::new(tr("Trapped:"), Bind::given(current.clone()), &entries).id_salt("file_info_trapped").show(ui);
                if let Some(next) = out.events.committed().cloned().filter(|next| *next != current) {
                    d.fields.insert("trapped".into(), Value::String(next));
                }
            });
        });
    });

    GroupBox::new(tr("Localized Titles & Descriptions"), None).id_salt("file_info_localized").show(ui, |ui, _| {
        lang_rows_editor(ui, d, "titleLangRows", &tr("Title Translations"), &tr("Add Title Translation"), lang);
        lang_rows_editor(ui, d, "descriptionLangRows", &tr("Description Translations"), &tr("Add Description Translation"), lang);
    });
}

fn rights_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("Copyright & Licensing"), None).id_salt("file_info_rights_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Copyright & Licensing")).id_salt("file_info_rights_fields").show(ui, |ui, _| {
            field(ui, &tr("Copyright Status:"), "copyrightStatus", |ui| {
                let opts = captioned(lang, &[("unknown", "Unknown"), ("copyrighted", "Copyrighted"), ("publicDomain", "Public Domain")]);
                select(ui, d, "copyrightStatus", &tr("Copyright Status:"), &opts, true);
            });
            field(ui, &tr("License Preset:"), "licensePreset", |ui| {
                let current_url = d.s("copyrightInfoUrl");
                let matched = LICENSE_PRESETS.iter().find(|(url, _, _)| !url.is_empty() && *url == current_url.trim()).map_or("", |(url, _, _)| *url);
                let entries: Vec<Entry<String>> = LICENSE_PRESETS.iter().map(|(url, label, _)| Entry::new((*url).to_owned(), tr(label))).collect();
                let out = Select::new(tr("License Preset:"), Bind::given(matched.to_owned()), &entries)
                    .keeps_name(true)
                    .id_salt("file_info_license_preset")
                    .show(ui);
                if let Some(picked) = out.events.committed().cloned()
                    && picked != matched
                    && !picked.is_empty()
                {
                    d.fields.insert("copyrightInfoUrl".into(), Value::String(picked.clone()));
                    if let Some((_, _, status)) = LICENSE_PRESETS.iter().find(|(url, _, _)| *url == picked)
                        && !status.is_empty()
                    {
                        d.fields.insert("copyrightStatus".into(), Value::String((*status).to_owned()));
                    }
                }
            });
            field(ui, &tr("Copyright Info URL:"), "copyrightInfoUrl", |ui| {
                text_input(
                    ui,
                    d,
                    "copyrightInfoUrl",
                    &tr("Copyright Info URL:"),
                    WIDE_CHARS,
                    Some("https://creativecommons.org/licenses/by/4.0/"),
                    true,
                );
            });
            field(ui, &tr("Copyright Notice:"), "copyrightNotice", |ui| {
                multiline_input(ui, d, "copyrightNotice", &tr("Copyright Notice:"), 2, WIDE_CHARS);
            });
            field(ui, &tr("Rights Owners:"), "owners", |ui| {
                text_input(ui, d, "owners", &tr("Rights Owners:"), WIDE_CHARS, Some("Owner 1; Owner 2"), true);
            });
            field(ui, &tr("Rights Certificate:"), "certificate", |ui| {
                text_input(ui, d, "certificate", &tr("Rights Certificate:"), WIDE_CHARS, None, true);
            });
        });
        note(ui, &tr("License URLs populate xmpRights:WebStatement, ali:license_ref, and cc:license for Creative Commons URLs."));
    });

    GroupBox::new(tr("Usage Terms"), None).id_salt("file_info_usage_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Usage Terms")).id_salt("file_info_usage_fields").show(ui, |ui, _| {
            field(ui, &tr("Usage Terms:"), "usageTerms", |ui| {
                multiline_input(ui, d, "usageTerms", &tr("Usage Terms:"), 2, WIDE_CHARS);
            });
        });
        lang_rows_editor(ui, d, "rightsLangRows", &tr("Copyright Notice Translations"), &tr("Add Rights Translation"), lang);
        lang_rows_editor(ui, d, "usageTermsLangRows", &tr("Usage Terms Translations"), &tr("Add Usage Terms Translation"), lang);
    });

    GroupBox::new(tr("Access & License Indicators (NISO ALI)"), None).id_salt("file_info_ali_box").show(ui, |ui, _| {
        check(ui, d, "freeToRead", &tr("Free to Read"), true);
        let free = d.b("freeToRead");
        FieldGroup::new(tr("Free to Read Dates")).id_salt("file_info_ali_fields").show(ui, |ui, _| {
            field(ui, &tr("Start Date:"), "freeToReadStartDate", |ui| {
                date_input(ui, d, "freeToReadStartDate", &tr("Start Date:"), lang, false, free);
            });
            field(ui, &tr("End Date:"), "freeToReadEndDate", |ui| {
                date_input(ui, d, "freeToReadEndDate", &tr("End Date:"), lang, false, free);
            });
        });
    });
}

fn publishing_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("Publication (PRISM 3.0)"), None).id_salt("file_info_pub_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Publication")).id_salt("file_info_pub_fields").show(ui, |ui, _| {
            field(ui, &tr("Publication / Journal:"), "publicationName", |ui| {
                text_input(ui, d, "publicationName", &tr("Publication / Journal:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Aggregation Type:"), "aggregationType", |ui| {
                let opts = captioned(lang, AGGREGATION_TYPES);
                select(ui, d, "aggregationType", &tr("Aggregation Type:"), &opts, true);
            });
            field(ui, &tr("Section:"), "section", |ui| {
                text_input(ui, d, "section", &tr("Section:"), MED_CHARS, Some("Original Research"), true);
            });
            field(ui, &tr("Publishers:"), "publishers", |ui| {
                text_input(ui, d, "publishers", &tr("Publishers:"), WIDE_CHARS, Some("Publisher 1; Publisher 2"), true);
            });
        });
    });

    GroupBox::new(tr("Identifiers & Links"), None).id_salt("file_info_pub_ids_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Identifiers & Links")).id_salt("file_info_pub_ids_fields").show(ui, |ui, _| {
            field(ui, &tr("DOI:"), "doi", |ui| {
                text_input(ui, d, "doi", &tr("DOI:"), MED_CHARS, Some("10.1234/example.2026.001"), true);
            });
            field(ui, &tr("Article / Publication URL:"), "url", |ui| {
                text_input(ui, d, "url", &tr("Article / Publication URL:"), WIDE_CHARS, Some("https://"), true);
            });
            field(ui, &tr("ISSN:"), "issn", |ui| {
                Row::new().id_salt("file_info_issn_row").show(ui, |ui, _| {
                    text_input(ui, d, "issn", &tr("ISSN:"), SHORT_CHARS, Some("1234-5678"), true);
                    Text::new(tr("eISSN:")).show(ui);
                    text_input(ui, d, "eIssn", &tr("eISSN:"), SHORT_CHARS, Some("8765-4321"), true);
                });
            });
            field(ui, &tr("ISBN:"), "isbn", |ui| {
                text_input(ui, d, "isbn", &tr("ISBN:"), MED_CHARS, None, true);
            });
        });
    });

    GroupBox::new(tr("Issue & Pagination"), None).id_salt("file_info_issue_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Issue & Pagination")).id_salt("file_info_issue_fields").show(ui, |ui, _| {
            field(ui, &tr("Volume:"), "volume", |ui| {
                Row::new().id_salt("file_info_vol_row").show(ui, |ui, _| {
                    text_input(ui, d, "volume", &tr("Volume:"), SHORT_CHARS, None, true);
                    Text::new(tr("Issue:")).show(ui);
                    text_input(ui, d, "issue", &tr("Issue:"), SHORT_CHARS, None, true);
                });
            });
            field(ui, &tr("Starting Page:"), "startingPage", |ui| {
                Row::new().id_salt("file_info_page_row").show(ui, |ui, _| {
                    text_input(ui, d, "startingPage", &tr("Starting Page:"), SHORT_CHARS, None, true);
                    Text::new(tr("Ending Page:")).show(ui);
                    text_input(ui, d, "endingPage", &tr("Ending Page:"), SHORT_CHARS, None, true);
                });
            });
            field(ui, &tr("Publication Date:"), "publicationDate", |ui| {
                date_input(ui, d, "publicationDate", &tr("Publication Date:"), lang, false, true);
            });
            field(ui, &tr("Cover Display Date:"), "coverDisplayDate", |ui| {
                text_input(ui, d, "coverDisplayDate", &tr("Cover Display Date:"), MED_CHARS, Some("Spring 2026"), true);
            });
        });
    });
}

fn dublin_core_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("Dublin Core"), None).id_salt("file_info_dc_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Dublin Core")).id_salt("file_info_dc_fields").show(ui, |ui, _| {
            field(ui, &tr("Contributors:"), "contributors", |ui| {
                text_input(ui, d, "contributors", &tr("Contributors:"), WIDE_CHARS, Some("Editor 1; Illustrator 2"), true);
            });
            field(ui, &tr("Identifier:"), "identifier", |ui| {
                text_input(ui, d, "identifier", &tr("Identifier:"), MED_CHARS, None, true);
            });
            field(ui, &tr("Source:"), "source", |ui| {
                text_input(ui, d, "source", &tr("Source:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Relations:"), "relations", |ui| {
                text_input(ui, d, "relations", &tr("Relations:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Coverage:"), "coverage", |ui| {
                text_input(ui, d, "coverage", &tr("Coverage:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Resource Types:"), "types", |ui| {
                text_input(ui, d, "types", &tr("Resource Types:"), WIDE_CHARS, Some("Text; Article"), true);
            });
        });
    });

    GroupBox::new(tr("XMP Basic"), None).id_salt("file_info_xmp_box").show(ui, |ui, _| {
        FieldGroup::new(tr("XMP Basic")).id_salt("file_info_xmp_fields").show(ui, |ui, _| {
            field(ui, &tr("Rating:"), "rating", |ui| {
                let opts = captioned(lang, RATING_OPTIONS);
                select(ui, d, "rating", &tr("Rating:"), &opts, true);
            });
            field(ui, &tr("Label:"), "label", |ui| {
                text_input(ui, d, "label", &tr("Label:"), MED_CHARS, None, true);
            });
            field(ui, &tr("Nickname:"), "nickname", |ui| {
                text_input(ui, d, "nickname", &tr("Nickname:"), MED_CHARS, None, true);
            });
            field(ui, &tr("Base URL:"), "baseUrl", |ui| {
                text_input(ui, d, "baseUrl", &tr("Base URL:"), WIDE_CHARS, Some("https://"), true);
            });
            field(ui, &tr("XMP Identifiers:"), "xmpIdentifiers", |ui| {
                text_input(ui, d, "xmpIdentifiers", &tr("XMP Identifiers:"), WIDE_CHARS, None, true);
            });
        });
    });

    GroupBox::new(tr("Media Management (xmpMM)"), None).id_salt("file_info_mm_box").show(ui, |ui, _| {
        FieldGroup::new(tr("Media Management")).id_salt("file_info_mm_fields").show(ui, |ui, _| {
            field(ui, &tr("Original Document ID:"), "originalDocumentId", |ui| {
                text_input(ui, d, "originalDocumentId", &tr("Original Document ID:"), WIDE_CHARS, None, true);
            });
            field(ui, &tr("Version ID:"), "versionId", |ui| {
                text_input(ui, d, "versionId", &tr("Version ID:"), SHORT_CHARS, Some("1"), true);
            });
        });
    });
}

fn custom_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("PDF Info & pdfx: Custom Properties"), None).id_salt("file_info_pdfx_box").show(ui, |ui, _| {
        note(ui, &tr("Written to both the PDF Info dictionary and XMP pdfx: namespace."));
        let mut rows: Vec<Value> = d.fields.get("customPropertyRows").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut changed = false;
        let mut remove = None;
        for (i, row) in rows.iter_mut().enumerate() {
            let key = row.get("key").and_then(Value::as_str).unwrap_or("").to_owned();
            let val = row.get("value").and_then(Value::as_str).unwrap_or("").to_owned();
            Row::new().id_salt(("file_info_pdfx_row", i)).show(ui, |ui, _| {
                let k_out = TextField::new(format!("{} {}", tr("Property Key:"), i + 1), Bind::given(key.clone()))
                    .placeholder(tr("Key"))
                    .width_chars(16)
                    .limit(None::<usize>)
                    .id_salt(("file_info_pdfx_key", i))
                    .show(ui);
                if let Some(next) = k_out.events.landed().filter(|next| **next != key).cloned() {
                    row["key"] = Value::String(next);
                    changed = true;
                }
                let v_out = TextField::new(format!("{} {}", tr("Property Value:"), i + 1), Bind::given(val.clone()))
                    .placeholder(tr("Value"))
                    .width_chars(24)
                    .limit(None::<usize>)
                    .id_salt(("file_info_pdfx_val", i))
                    .show(ui);
                if let Some(next) = v_out.events.landed().filter(|next| **next != val).cloned() {
                    row["value"] = Value::String(next);
                    changed = true;
                }
                if Button::new(tr("Delete")).id_salt(("file_info_pdfx_del", i)).show(ui).clicked() {
                    remove = Some(i);
                }
            });
            let k_check = row.get("key").and_then(Value::as_str).unwrap_or("").trim();
            if !k_check.is_empty()
                && let Err(e) = validate_custom_info_key(k_check)
            {
                Text::new(e).tone(Tone::Bad).sizing(Sizing::FillWidth).show(ui);
            }
        }
        if Button::new(tr("Add Property")).id_salt("file_info_pdfx_add").show(ui).clicked() {
            rows.push(json!({"key": "", "value": ""}));
            changed = true;
        }
        if let Some(i) = remove {
            rows.remove(i);
            changed = true;
        }
        if changed {
            d.fields.insert("customPropertyRows".into(), Value::Array(rows));
        }
    });

    GroupBox::new(tr("Custom XMP Namespaces"), None).id_salt("file_info_ns_box").show(ui, |ui, _| {
        note(ui, &tr("Declare custom XML namespaces before using them in typed XMP properties below."));
        let mut rows: Vec<Value> = d.fields.get("customNamespaceRows").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut changed = false;
        let mut remove = None;
        for (i, row) in rows.iter_mut().enumerate() {
            let prefix = row.get("prefix").and_then(Value::as_str).unwrap_or("").to_owned();
            let uri = row.get("uri").and_then(Value::as_str).unwrap_or("").to_owned();
            Row::new().id_salt(("file_info_ns_row", i)).show(ui, |ui, _| {
                let p_out = TextField::new(format!("{} {}", tr("Namespace Prefix:"), i + 1), Bind::given(prefix.clone()))
                    .placeholder("acme".to_owned())
                    .width_chars(10)
                    .limit(None::<usize>)
                    .id_salt(("file_info_ns_prefix", i))
                    .show(ui);
                if let Some(next) = p_out.events.landed().filter(|next| **next != prefix).cloned() {
                    row["prefix"] = Value::String(next);
                    changed = true;
                }
                let u_out = TextField::new(format!("{} {}", tr("Namespace URI:"), i + 1), Bind::given(uri.clone()))
                    .placeholder("https://ns.example.org/pdf/1.0/".to_owned())
                    .width_chars(30)
                    .limit(None::<usize>)
                    .id_salt(("file_info_ns_uri", i))
                    .show(ui);
                if let Some(next) = u_out.events.landed().filter(|next| **next != uri).cloned() {
                    row["uri"] = Value::String(next);
                    changed = true;
                }
                if Button::new(tr("Delete")).id_salt(("file_info_ns_del", i)).show(ui).clicked() {
                    remove = Some(i);
                }
            });
            let p_check = row.get("prefix").and_then(Value::as_str).unwrap_or("").trim();
            let u_check = row.get("uri").and_then(Value::as_str).unwrap_or("").trim();
            if (!p_check.is_empty() || !u_check.is_empty())
                && let Err(e) = validate_custom_namespace(p_check, u_check)
            {
                Text::new(e).tone(Tone::Bad).sizing(Sizing::FillWidth).show(ui);
            }
        }
        if Button::new(tr("Add Namespace")).id_salt("file_info_ns_add").show(ui).clicked() {
            rows.push(json!({"prefix": "", "uri": ""}));
            changed = true;
        }
        if let Some(i) = remove {
            rows.remove(i);
            changed = true;
        }
        if changed {
            d.fields.insert("customNamespaceRows".into(), Value::Array(rows));
        }
    });

    GroupBox::new(tr("Custom XMP Properties"), None).id_salt("file_info_xmp_custom_box").show(ui, |ui, _| {
        let prefixes: Vec<String> = d
            .fields
            .get("customNamespaceRows")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|r| r.get("prefix").and_then(Value::as_str))
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let mut rows: Vec<Value> = d.fields.get("xmpCustomRows").and_then(Value::as_array).cloned().unwrap_or_default();
        let mut changed = false;
        let mut remove = None;
        let kind_entries: Vec<Entry<String>> = XMP_VALUE_KINDS.iter().map(|(k, l)| Entry::new((*k).to_owned(), tr(l))).collect();
        for (i, row) in rows.iter_mut().enumerate() {
            let prefix = row.get("prefix").and_then(Value::as_str).unwrap_or("").to_owned();
            let name = row.get("name").and_then(Value::as_str).unwrap_or("").to_owned();
            let kind = row.get("kind").and_then(Value::as_str).unwrap_or("text").to_owned();
            let text = row.get("text").and_then(Value::as_str).unwrap_or("").to_owned();
            let bool_val = row.get("boolVal").and_then(Value::as_bool).unwrap_or(false);
            let int_val = row.get("intVal").and_then(Value::as_i64).unwrap_or(0);

            Stack::new().id_salt(("file_info_xmp_prop", i)).fill_width().show(ui, |ui, _| {
                Row::new().id_salt(("file_info_xmp_prop_head", i)).show(ui, |ui, _| {
                    if !prefixes.is_empty() {
                        let ns_entries: Vec<Entry<String>> = prefixes.iter().map(|p| Entry::new(p.clone(), p.clone())).collect();
                        let mut picker = Select::new(format!("{} {}", tr("XMP Prefix:"), i + 1), Bind::given(prefix.clone()), &ns_entries)
                            .keeps_name(true)
                            .id_salt(("file_info_xmp_prefix", i));
                        if !prefixes.contains(&prefix) {
                            picker = picker.placeholder(if prefix.is_empty() { tr("Prefix") } else { prefix.clone() });
                        }
                        if let Some(next) = picker.show(ui).events.committed().cloned().filter(|next| *next != prefix) {
                            row["prefix"] = Value::String(next);
                            changed = true;
                        }
                    } else {
                        let p_out = TextField::new(format!("{} {}", tr("XMP Prefix:"), i + 1), Bind::given(prefix.clone()))
                            .placeholder(tr("Prefix"))
                            .width_chars(8)
                            .limit(None::<usize>)
                            .id_salt(("file_info_xmp_prefix_txt", i))
                            .show(ui);
                        if let Some(next) = p_out.events.landed().filter(|next| **next != prefix).cloned() {
                            row["prefix"] = Value::String(next);
                            changed = true;
                        }
                    }
                    let n_out = TextField::new(format!("{} {}", tr("XMP Property Name:"), i + 1), Bind::given(name.clone()))
                        .placeholder(tr("Property Name"))
                        .width_chars(14)
                        .limit(None::<usize>)
                        .id_salt(("file_info_xmp_name", i))
                        .show(ui);
                    if let Some(next) = n_out.events.landed().filter(|next| **next != name).cloned() {
                        row["name"] = Value::String(next);
                        changed = true;
                    }
                    let k_out = Select::new(format!("{} {}", tr("XMP Type:"), i + 1), Bind::given(kind.clone()), &kind_entries)
                        .keeps_name(true)
                        .id_salt(("file_info_xmp_kind", i))
                        .show(ui);
                    if let Some(next) = k_out.events.committed().cloned().filter(|next| *next != kind) {
                        row["kind"] = Value::String(next);
                        changed = true;
                    }
                    if Button::new(tr("Delete")).id_salt(("file_info_xmp_del", i)).show(ui).clicked() {
                        remove = Some(i);
                    }
                });
                Row::new().id_salt(("file_info_xmp_prop_val", i)).show(ui, |ui, _| {
                    let cur_kind = row.get("kind").and_then(Value::as_str).unwrap_or("text");
                    match cur_kind {
                        "bool" => {
                            let out = Checkbox::new(Bind::given(bool_val)).label(tr("True")).id_salt(("file_info_xmp_bool", i)).show(ui);
                            if let Some(next) = out.events.committed().copied().filter(|next| *next != bool_val) {
                                row["boolVal"] = Value::Bool(next);
                                changed = true;
                            }
                        }
                        "integer" => {
                            let out = NumberField::new(format!("{} {}", tr("XMP Value:"), i + 1), Bind::given(Some(int_val as f64)))
                                .id_salt(("file_info_xmp_int", i))
                                .range(-1_000_000_000.0..=1_000_000_000.0)
                                .step(1.0)
                                .step_arrows(StepArrows::Leading)
                                .snap_typed(true)
                                .fixed_decimals(0)
                                .commit_decimals(0)
                                .show(ui);
                            if let Some(v) = out.edit.events.landed().copied().flatten().filter(|v| v.is_finite()) {
                                let n = v.round() as i64;
                                if n != int_val {
                                    row["intVal"] = json!(n);
                                    changed = true;
                                }
                            }
                        }
                        _ => {
                            let hint = match cur_kind {
                                "seq" | "bag" => "item1; item2",
                                "langAlt" => "en=English; es=Español",
                                "date" => "YYYY-MM-DDTHH:MM:SSZ",
                                "url" => "https://",
                                _ => "Value",
                            };
                            let v_out = TextField::new(format!("{} {}", tr("XMP Value:"), i + 1), Bind::given(text.clone()))
                                .placeholder(tr(hint))
                                .width_chars(36)
                                .limit(None::<usize>)
                                .id_salt(("file_info_xmp_val", i))
                                .show(ui);
                            if let Some(next) = v_out.events.landed().filter(|next| **next != text).cloned() {
                                row["text"] = Value::String(next);
                                changed = true;
                            }
                        }
                    }
                });
            });
        }
        if Button::new(tr("Add XMP Property")).id_salt("file_info_xmp_add").show(ui).clicked() {
            let default_prefix = prefixes.first().cloned().unwrap_or_default();
            rows.push(json!({"prefix": default_prefix, "name": "", "kind": "text", "text": "", "boolVal": false, "intVal": 0}));
            changed = true;
        }
        if let Some(i) = remove {
            rows.remove(i);
            changed = true;
        }
        if changed {
            d.fields.insert("xmpCustomRows".into(), Value::Array(rows));
        }
    });
}

fn pdf_options_section(ui: &mut Ui, d: &mut Dialog, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();

    GroupBox::new(tr("PDF Metadata Export"), None).id_salt("file_info_pdf_opts_box").show(ui, |ui, _| {
        check(ui, d, "syncDcSubject", &tr("Mirror Keywords to Dublin Core (dc:subject)"), true);
        FieldGroup::new(tr("PDF/A Extension Schemas")).id_salt("file_info_pdfa_ext_fields").show(ui, |ui, _| {
            field(ui, &tr("PDF/A Extension Schemas:"), "pdfaExtensions", |ui| {
                let current = d.s("pdfaExtensions");
                let current = if matches!(current.as_str(), "always" | "never") { current } else { "auto".to_owned() };
                let entries = [
                    Entry::new("auto".to_owned(), tr("Auto")),
                    Entry::new("always".to_owned(), tr("Always")),
                    Entry::new("never".to_owned(), tr("Never")),
                ];
                let out = Segmented::new(tr("PDF/A Extension Schemas:"), Bind::given(current.clone()), &entries)
                    .id_salt("file_info_pdfa_extensions")
                    .show(ui);
                if let Some(next) = out.events.committed().cloned().filter(|next| *next != current) {
                    d.fields.insert("pdfaExtensions".into(), Value::String(next));
                }
            });
        });
        note(ui, &tr("Auto emits pdfaExtension:schemas declarations for custom, PRISM, Creative Commons and ALI metadata when exporting PDF/A."));
    });
}

fn lang_rows_editor(ui: &mut Ui, d: &mut Dialog, rows_key: &str, heading: &str, add_label: &str, lang: &str) {
    let tr = |s: &str| crate::i18n::tr(lang, s).to_string();
    Stack::new().id_salt(("file_info_lang_group", rows_key)).fill_width().show(ui, |ui, _| {
        Text::new(heading.to_owned()).show(ui);
        let mut rows: Vec<Value> = d.fields.get(rows_key).and_then(Value::as_array).cloned().unwrap_or_default();
        let mut changed = false;
        let mut remove = None;
        for (i, row) in rows.iter_mut().enumerate() {
            let code = row.get("lang").and_then(Value::as_str).unwrap_or("").to_owned();
            let text = row.get("text").and_then(Value::as_str).unwrap_or("").to_owned();
            Row::new().id_salt(("file_info_lang_row", rows_key, i)).show(ui, |ui, _| {
                let c_out = TextField::new(format!("{} {}", tr("Language:"), i + 1), Bind::given(code.clone()))
                    .placeholder("es".to_owned())
                    .width_chars(8)
                    .limit(None::<usize>)
                    .id_salt(("file_info_lang_code", rows_key, i))
                    .show(ui);
                if let Some(next) = c_out.events.landed().filter(|next| **next != code).cloned() {
                    row["lang"] = Value::String(next);
                    changed = true;
                }
                let t_out = TextField::new(format!("{} {}", heading, i + 1), Bind::given(text.clone()))
                    .placeholder(tr("Translated text"))
                    .width_chars(30)
                    .limit(None::<usize>)
                    .id_salt(("file_info_lang_text", rows_key, i))
                    .show(ui);
                if let Some(next) = t_out.events.landed().filter(|next| **next != text).cloned() {
                    row["text"] = Value::String(next);
                    changed = true;
                }
                if Button::new(tr("Delete")).id_salt(("file_info_lang_del", rows_key, i)).show(ui).clicked() {
                    remove = Some(i);
                }
            });
        }
        if Button::new(add_label.to_owned()).id_salt(("file_info_lang_add", rows_key)).show(ui).clicked() {
            rows.push(json!({"lang": "", "text": ""}));
            changed = true;
        }
        if let Some(i) = remove {
            rows.remove(i);
            changed = true;
        }
        if changed {
            d.fields.insert(rows_key.into(), Value::Array(rows));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::table_layout_kit as kit;
    use super::*;
    use designcraft_doc::file_info::{CopyrightStatus, PdfAExtensionMode, TrappedStatus};
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;

    const BUTTON: &[Role] = &[Role::Button];

    #[test]
    fn file_info_dialog_edits_extended_sections_and_custom_properties() {
        let mut app = kit::app(1, false);
        crate::dialogs::open_file_info(&mut app);
        let mut h = kit::harness_sized(app, egui::vec2(1024.0, 760.0));
        let _ = h.get_by_role_and_label(Role::Dialog, "File Info");

        kit::type_and_commit(&mut h, "Document Title:", 0, "Research Paper");
        kit::type_and_commit(&mut h, "Author:", 0, "Jane Doe; John Smith");
        kit::type_and_commit(&mut h, "Languages:", 0, "en; es");
        kit::click(&mut h, &[Role::RadioButton, Role::Button], "False", 0);

        h.state_mut().ui.dialog.as_mut().unwrap().fields.insert("section".into(), json!("rights"));
        h.step();
        kit::pick(&mut h, "License Preset:", "CC BY 4.0 (Attribution)");
        kit::click(&mut h, &[Role::CheckBox], "Free to Read", 0);
        kit::click(&mut h, &[Role::MultilineTextInput], "Copyright Notice:", 0);
        kit::event(&mut h, egui::Event::Text("© 2026 Authors".into()));
        h.step();

        h.state_mut().ui.dialog.as_mut().unwrap().fields.insert("section".into(), json!("publishing"));
        h.step();
        kit::type_and_commit(&mut h, "Publication / Journal:", 0, "Journal of Layout");
        kit::type_and_commit(&mut h, "DOI:", 0, "10.1234/jol.2026.1");

        h.state_mut().ui.dialog.as_mut().unwrap().fields.insert("section".into(), json!("dublinCore"));
        h.step();
        kit::pick(&mut h, "Rating:", "5 Stars");
        kit::type_and_commit(&mut h, "Label:", 0, "Final");

        h.state_mut().ui.dialog.as_mut().unwrap().fields.insert("section".into(), json!("custom"));
        h.step();
        kit::click(&mut h, BUTTON, "Add Property", 0);
        kit::type_and_commit(&mut h, "Property Key: 1", 0, "Project Code");
        kit::type_and_commit(&mut h, "Property Value: 1", 0, "PX-99");
        kit::click(&mut h, BUTTON, "Add Namespace", 0);
        kit::type_and_commit(&mut h, "Namespace Prefix: 1", 0, "acme");
        kit::type_and_commit(&mut h, "Namespace URI: 1", 0, "https://ns.acme.example/1.0/");
        kit::click(&mut h, BUTTON, "Add XMP Property", 0);
        kit::type_and_commit(&mut h, "XMP Property Name: 1", 0, "Department");
        kit::type_and_commit(&mut h, "XMP Value: 1", 0, "Research");

        h.state_mut().ui.dialog.as_mut().unwrap().fields.insert("section".into(), json!("pdfOptions"));
        h.step();
        kit::click(&mut h, &[Role::RadioButton, Role::Button], "Always", 0);

        kit::click(&mut h, BUTTON, "OK", 0);
        assert!(h.state().ui.dialog.is_none(), "dialog should close on valid OK");

        let info = &h.state().session.active().unwrap().doc.file_info;
        assert_eq!(info.document_title, "Research Paper");
        assert_eq!(info.authors_list(), vec!["Jane Doe", "John Smith"]);
        assert_eq!(info.languages, vec!["en", "es"]);
        assert_eq!(info.trapped, TrappedStatus::False);
        assert!(info.free_to_read);
        assert_eq!(info.copyright_notice, "© 2026 Authors");
        assert_eq!(info.copyright_info_url, "https://creativecommons.org/licenses/by/4.0/");
        assert_eq!(info.copyright_status, CopyrightStatus::Copyrighted);
        assert_eq!(info.publication_name, "Journal of Layout");
        assert_eq!(info.doi, "10.1234/jol.2026.1");
        assert_eq!(info.rating, Some(5));
        assert_eq!(info.label, "Final");
        assert_eq!(info.custom_properties.get("Project Code").map(String::as_str), Some("PX-99"));
        assert_eq!(info.custom_namespaces.get("acme").map(String::as_str), Some("https://ns.acme.example/1.0/"));
        assert_eq!(info.xmp_custom_properties.len(), 1);
        assert_eq!(info.xmp_custom_properties[0].name, "Department");
        assert_eq!(info.pdfa_extensions, PdfAExtensionMode::Always);
    }

    #[test]
    fn file_info_dialog_keeps_open_on_validation_error() {
        let mut app = kit::app(1, false);
        crate::dialogs::open_file_info(&mut app);
        let mut h = kit::harness_sized(app, egui::vec2(1024.0, 760.0));
        kit::type_and_commit(&mut h, "Creation Date:", 0, "not-a-valid-date");
        kit::click(&mut h, BUTTON, "OK", 0);
        assert!(h.state().ui.dialog.is_some(), "dialog stays open on invalid date");
        assert!(!h.state().ui.dialog.as_ref().unwrap().s("error").is_empty());
    }
}
