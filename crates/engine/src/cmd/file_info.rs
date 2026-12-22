use std::collections::BTreeMap;

use designcraft_doc::file_info::{
    CopyrightStatus, CustomXmpProperty, CustomXmpValue, FileInfo, MetadataDate, PdfAExtensionMode, TrappedStatus, clean_keywords,
    is_valid_xml_ncname, parse_keywords, parse_semicolon_list, validate_custom_info_key, validate_custom_namespace,
};
use serde_json::{Map, Value, json};

use super::{CommandSpec, bad, cmd, has_doc};
use crate::{Result, Session};

const ID: &str = "file.info";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "file.info",
            "File Info…",
            ["File"],
            None,
            "{documentTitle?, titleLang?, author?, authors?, description?, descriptionLang?, keywords?, languages?, creatorTool?, producer?, creationDate?, modificationDate?, trapped?, copyrightStatus?, copyrightNotice?, copyrightInfoUrl?, rightsLang?, usageTerms?, usageTermsLang?, owners?, certificate?, freeToRead?, freeToReadStartDate?, freeToReadEndDate?, publicationName?, aggregationType?, section?, publishers?, doi?, url?, issn?, eIssn?, isbn?, volume?, issue?, startingPage?, endingPage?, publicationDate?, coverDisplayDate?, contributors?, identifier?, source?, relations?, coverage?, types?, baseUrl?, label?, rating?, nickname?, xmpIdentifiers?, originalDocumentId?, versionId?, customProperties?, customNamespaces?, xmpCustomProperties?, pdfaExtensions?, syncDcSubject?}: each field given replaces the stored one (\"\" or null clears it) → the file info",
            has_doc,
            file_info
        ),
        cmd!(query "file.info.get", "File Info", [], None, "{} → the file info, without changing the document", has_doc, |s, _| Ok(to_json(
            &s.doc()?.doc.file_info
        ))),
    ]
}

fn file_info(s: &mut Session, p: &Value) -> Result<Value> {
    let cur = s.doc()?.doc.file_info.clone();
    let o = match p {
        Value::Null => return Ok(to_json(&cur)),
        Value::Object(o) if o.is_empty() => return Ok(to_json(&cur)),
        Value::Object(o) => o,
        _ => return Err(bad(ID, "the parameters must be an object of fields")),
    };
    let next = apply(&cur, o)?;
    if next == cur {
        return Ok(to_json(&cur));
    }
    s.edit(|d, _| {
        d.file_info = next;
        Ok(to_json(&d.file_info))
    })
}

fn parse_string_list(key: &str, v: &Value, split_commas: bool) -> Result<Vec<String>> {
    match v {
        Value::Null => Ok(Vec::new()),
        Value::String(t) => Ok(if split_commas { parse_keywords(t) } else { parse_semicolon_list(t) }),
        Value::Array(a) => {
            let words: Option<Vec<&str>> = a.iter().map(Value::as_str).collect();
            Ok(clean_keywords(words.ok_or_else(|| bad(ID, format!("`{key}` must be strings")))?))
        }
        _ => Err(bad(ID, format!("`{key}` must be a list of strings or one string"))),
    }
}

fn parse_lang_map(key: &str, v: &Value) -> Result<BTreeMap<String, String>> {
    match v {
        Value::Null => Ok(BTreeMap::new()),
        Value::Object(map) => {
            let mut out = BTreeMap::new();
            for (lang, val) in map {
                let lang = lang.trim();
                if lang.is_empty() {
                    return Err(bad(ID, format!("`{key}` language tag cannot be empty")));
                }
                match val {
                    Value::Null => {}
                    Value::String(text) => {
                        let trimmed = text.trim();
                        if !trimmed.is_empty() {
                            out.insert(lang.to_string(), trimmed.to_string());
                        }
                    }
                    _ => return Err(bad(ID, format!("`{key}.{lang}` must be a string"))),
                }
            }
            Ok(out)
        }
        _ => Err(bad(ID, format!("`{key}` must be an object mapping language tags to strings"))),
    }
}

fn parse_custom_properties(v: &Value) -> Result<BTreeMap<String, String>> {
    match v {
        Value::Null => Ok(BTreeMap::new()),
        Value::Object(map) => {
            let mut out = BTreeMap::new();
            for (k, val) in map {
                let key = k.trim();
                validate_custom_info_key(key).map_err(|e| bad(ID, e))?;
                match val {
                    Value::Null => {}
                    Value::String(s) => {
                        out.insert(key.to_string(), s.trim().to_string());
                    }
                    _ => return Err(bad(ID, format!("`customProperties.{key}` must be a string"))),
                }
            }
            Ok(out)
        }
        _ => Err(bad(ID, "`customProperties` must be an object of key/value strings")),
    }
}

fn parse_custom_namespaces(v: &Value) -> Result<BTreeMap<String, String>> {
    match v {
        Value::Null => Ok(BTreeMap::new()),
        Value::Object(map) => {
            let mut out = BTreeMap::new();
            for (prefix, val) in map {
                let prefix = prefix.trim();
                let uri = match val {
                    Value::String(s) => s.trim(),
                    _ => return Err(bad(ID, format!("`customNamespaces.{prefix}` must be a string URI"))),
                };
                validate_custom_namespace(prefix, uri).map_err(|e| bad(ID, e))?;
                out.insert(prefix.to_string(), uri.to_string());
            }
            Ok(out)
        }
        _ => Err(bad(ID, "`customNamespaces` must be an object mapping prefixes to URIs")),
    }
}

fn parse_xmp_custom_properties(v: &Value) -> Result<Vec<CustomXmpProperty>> {
    match v {
        Value::Null => Ok(Vec::new()),
        Value::Array(items) => {
            let mut out = Vec::with_capacity(items.len());
            for (idx, item) in items.iter().enumerate() {
                let prop: CustomXmpProperty =
                    serde_json::from_value(item.clone()).map_err(|e| bad(ID, format!("`xmpCustomProperties[{idx}]`: {e}")))?;
                let prefix = prop.prefix.trim().to_string();
                let name = prop.name.trim().to_string();
                if prefix.is_empty() {
                    return Err(bad(ID, format!("`xmpCustomProperties[{idx}]` prefix cannot be empty")));
                }
                if !is_valid_xml_ncname(&name) {
                    return Err(bad(ID, format!("invalid custom XMP property name `{name}`: must be a valid XML NCName")));
                }
                let value = match prop.value {
                    CustomXmpValue::Text(s) => CustomXmpValue::Text(s.trim().to_string()),
                    CustomXmpValue::Url(s) => CustomXmpValue::Url(s.trim().to_string()),
                    CustomXmpValue::Date(s) => {
                        let trimmed = s.trim();
                        MetadataDate::parse(trimmed).map_err(|e| bad(ID, format!("`{prefix}:{name}`: {e}")))?;
                        CustomXmpValue::Date(trimmed.to_string())
                    }
                    CustomXmpValue::Seq(list) => CustomXmpValue::Seq(clean_keywords(list.iter().map(String::as_str))),
                    CustomXmpValue::Bag(list) => CustomXmpValue::Bag(clean_keywords(list.iter().map(String::as_str))),
                    CustomXmpValue::LangAlt(map) => {
                        let mut cleaned = BTreeMap::new();
                        for (lang, text) in map {
                            let l = lang.trim();
                            let t = text.trim();
                            if !l.is_empty() && !t.is_empty() {
                                cleaned.insert(l.to_string(), t.to_string());
                            }
                        }
                        CustomXmpValue::LangAlt(cleaned)
                    }
                    other => other,
                };
                out.push(CustomXmpProperty { prefix, name, value });
            }
            Ok(out)
        }
        _ => Err(bad(ID, "`xmpCustomProperties` must be an array")),
    }
}

fn apply(cur: &FileInfo, o: &Map<String, Value>) -> Result<FileInfo> {
    let mut f = cur.clone();
    for (key, v) in o {
        match key.as_str() {
            "keywords" => {
                f.keywords = parse_string_list(key, v, true)?;
                continue;
            }
            "authors" => {
                f.author = parse_string_list(key, v, false)?.join("; ");
                continue;
            }
            "languages" => {
                f.languages = parse_string_list(key, v, false)?;
                continue;
            }
            "owners" => {
                f.owners = parse_string_list(key, v, false)?;
                continue;
            }
            "publishers" => {
                f.publishers = parse_string_list(key, v, false)?;
                continue;
            }
            "contributors" => {
                f.contributors = parse_string_list(key, v, false)?;
                continue;
            }
            "relations" => {
                f.relations = parse_string_list(key, v, false)?;
                continue;
            }
            "types" => {
                f.types = parse_string_list(key, v, false)?;
                continue;
            }
            "xmpIdentifiers" => {
                f.xmp_identifiers = parse_string_list(key, v, false)?;
                continue;
            }
            "titleLang" => {
                f.title_lang = parse_lang_map(key, v)?;
                continue;
            }
            "descriptionLang" => {
                f.description_lang = parse_lang_map(key, v)?;
                continue;
            }
            "rightsLang" => {
                f.rights_lang = parse_lang_map(key, v)?;
                continue;
            }
            "usageTermsLang" => {
                f.usage_terms_lang = parse_lang_map(key, v)?;
                continue;
            }
            "trapped" => {
                f.trapped = match v {
                    Value::Null => TrappedStatus::Unset,
                    Value::Bool(true) => TrappedStatus::True,
                    Value::Bool(false) => TrappedStatus::False,
                    Value::String(s) => TrappedStatus::parse(s).map_err(|e| bad(ID, e))?,
                    _ => return Err(bad(ID, "`trapped` must be a string or boolean")),
                };
                continue;
            }
            "copyrightStatus" => {
                f.copyright_status = match v {
                    Value::Null => CopyrightStatus::Unknown,
                    Value::Bool(true) => CopyrightStatus::Copyrighted,
                    Value::Bool(false) => CopyrightStatus::PublicDomain,
                    Value::String(s) => CopyrightStatus::parse(s).map_err(|e| bad(ID, e))?,
                    _ => return Err(bad(ID, "`copyrightStatus` must be a string or boolean")),
                };
                continue;
            }
            "pdfaExtensions" => {
                f.pdfa_extensions = match v {
                    Value::Null => PdfAExtensionMode::Auto,
                    Value::String(s) => PdfAExtensionMode::parse(s).map_err(|e| bad(ID, e))?,
                    _ => return Err(bad(ID, "`pdfaExtensions` must be auto, always or never")),
                };
                continue;
            }
            "freeToRead" => {
                f.free_to_read = match v {
                    Value::Null => false,
                    Value::Bool(b) => *b,
                    _ => return Err(bad(ID, "`freeToRead` must be a boolean")),
                };
                continue;
            }
            "syncDcSubject" => {
                f.sync_dc_subject = match v {
                    Value::Null => true,
                    Value::Bool(b) => *b,
                    _ => return Err(bad(ID, "`syncDcSubject` must be a boolean")),
                };
                continue;
            }
            "rating" => {
                f.rating = match v {
                    Value::Null => None,
                    Value::String(s) if s.trim().is_empty() => None,
                    Value::String(s) => {
                        let n: i8 = s.trim().parse().map_err(|_| bad(ID, "`rating` must be -1 or 0..=5"))?;
                        if !(-1..=5).contains(&n) {
                            return Err(bad(ID, "`rating` must be -1 (rejected) or 0..=5"));
                        }
                        Some(n)
                    }
                    Value::Number(n) => {
                        let val = n.as_i64().ok_or_else(|| bad(ID, "`rating` must be a whole number (-1 or 0..=5)"))?;
                        if !(-1..=5).contains(&val) {
                            return Err(bad(ID, "`rating` must be -1 (rejected) or 0..=5"));
                        }
                        Some(val as i8)
                    }
                    _ => return Err(bad(ID, "`rating` must be null or an integer in -1..=5")),
                };
                continue;
            }
            "customProperties" => {
                f.custom_properties = parse_custom_properties(v)?;
                continue;
            }
            "customNamespaces" => {
                f.custom_namespaces = parse_custom_namespaces(v)?;
                continue;
            }
            "xmpCustomProperties" => {
                f.xmp_custom_properties = parse_xmp_custom_properties(v)?;
                continue;
            }
            _ => {}
        }
        let field = match key.as_str() {
            "documentTitle" => &mut f.document_title,
            "author" => &mut f.author,
            "description" => &mut f.description,
            "copyrightNotice" => &mut f.copyright_notice,
            "copyrightInfoUrl" => &mut f.copyright_info_url,
            "creatorTool" => &mut f.creator_tool,
            "producer" => &mut f.producer,
            "creationDate" => &mut f.creation_date,
            "modificationDate" => &mut f.modification_date,
            "usageTerms" => &mut f.usage_terms,
            "certificate" => &mut f.certificate,
            "freeToReadStartDate" => &mut f.free_to_read_start_date,
            "freeToReadEndDate" => &mut f.free_to_read_end_date,
            "publicationName" => &mut f.publication_name,
            "aggregationType" => &mut f.aggregation_type,
            "section" => &mut f.section,
            "doi" => &mut f.doi,
            "url" => &mut f.url,
            "issn" => &mut f.issn,
            "eIssn" => &mut f.e_issn,
            "isbn" => &mut f.isbn,
            "volume" => &mut f.volume,
            "issue" => &mut f.issue,
            "startingPage" => &mut f.starting_page,
            "endingPage" => &mut f.ending_page,
            "publicationDate" => &mut f.publication_date,
            "coverDisplayDate" => &mut f.cover_display_date,
            "identifier" => &mut f.identifier,
            "source" => &mut f.source,
            "coverage" => &mut f.coverage,
            "baseUrl" => &mut f.base_url,
            "label" => &mut f.label,
            "nickname" => &mut f.nickname,
            "originalDocumentId" => &mut f.original_document_id,
            "versionId" => &mut f.version_id,
            other => return Err(bad(ID, format!("unknown field `{other}`"))),
        };
        *field = match v {
            Value::Null => String::new(),
            Value::String(t) => t.trim().to_string(),
            _ => return Err(bad(ID, format!("`{key}` must be a string"))),
        };
    }

    for (name, val) in [
        ("creationDate", f.creation_date.as_str()),
        ("modificationDate", f.modification_date.as_str()),
        ("publicationDate", f.publication_date.as_str()),
        ("freeToReadStartDate", f.free_to_read_start_date.as_str()),
        ("freeToReadEndDate", f.free_to_read_end_date.as_str()),
    ] {
        if !val.is_empty() {
            MetadataDate::parse(val).map_err(|e| bad(ID, format!("`{name}`: {e}")))?;
        }
    }
    for prop in &f.xmp_custom_properties {
        if !f.custom_namespaces.contains_key(&prop.prefix) {
            return Err(bad(ID, format!("custom XMP property `{}:{}` references undeclared namespace `{}`", prop.prefix, prop.name, prop.prefix)));
        }
    }

    Ok(f)
}

fn to_json(f: &FileInfo) -> Value {
    let mut v = serde_json::to_value(f).unwrap_or_else(|_| json!({}));
    if let Some(o) = v.as_object_mut() {
        o.insert("syncDcSubject".into(), json!(f.sync_dc_subject));
    }
    v
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    fn session() -> Session {
        let mut s = Session::new();
        s.execute("file.new", &json!({"pages": 1, "title": "flyer-v3"})).unwrap();
        s
    }

    #[test]
    fn file_info_sets_reads_and_clears_the_fields() {
        let mut s = session();
        let empty = s.execute("file.info", &json!({})).unwrap();
        assert_eq!(empty["documentTitle"], "");
        assert_eq!(empty["keywords"], json!([]));
        let r = s
            .execute(
                "file.info",
                &json!({"documentTitle": " Spring Catalog ", "author": "Ana Ruiz", "description": "Shoes", "keywords": "spring; shoes, spring",
                    "copyrightNotice": "© 2026 Ana Ruiz", "copyrightInfoUrl": "https://example.com/rights"}),
            )
            .unwrap();
        assert_eq!(r["documentTitle"], "Spring Catalog");
        assert_eq!(r["keywords"], json!(["spring", "shoes"]));
        assert_eq!(s.execute("file.info", &json!({})).unwrap(), r, "a read returns what was set");
        let info = &s.doc().unwrap().doc.file_info;
        assert_eq!((info.author.as_str(), info.copyright_info_url.as_str()), ("Ana Ruiz", "https://example.com/rights"));
        assert_eq!(s.doc().unwrap().doc.title, "flyer-v3", "the document's name stays");
        let r = s.execute("file.info", &json!({"author": "", "keywords": ["  catalog ", ""], "description": null})).unwrap();
        assert_eq!((r["author"].as_str(), r["description"].as_str(), r["documentTitle"].as_str()), (Some(""), Some(""), Some("Spring Catalog")));
        assert_eq!(r["keywords"], json!(["catalog"]));
    }

    #[test]
    fn file_info_sets_extended_pdf_scholarly_and_custom_fields() {
        let mut s = session();
        let r = s
            .execute(
                "file.info",
                &json!({
                    "documentTitle": "Standards-Compliant PDF Metadata",
                    "titleLang": {"es": "Metadatos PDF"},
                    "authors": ["Jane Doe", "José García"],
                    "languages": ["en", "es"],
                    "creatorTool": "DesignCraft Studio",
                    "producer": "Custom PDF",
                    "creationDate": "2025-05-01T12:00:00Z",
                    "trapped": "false",
                    "copyrightStatus": "copyrighted",
                    "freeToRead": true,
                    "freeToReadStartDate": "2025-01-01",
                    "publicationName": "Journal of Document Engineering",
                    "doi": "10.1234/jde.2025.001",
                    "volume": "12",
                    "issue": "3",
                    "startingPage": "10",
                    "endingPage": "25",
                    "publicationDate": "2025-03-15",
                    "rating": 4,
                    "customProperties": {"Project Code": "PX-42"},
                    "customNamespaces": {"acme": "https://ns.acme.example/pdf/1.0/"},
                    "xmpCustomProperties": [
                        {"prefix": "acme", "name": "Approved", "value": {"type": "bool", "value": true}},
                        {"prefix": "acme", "name": "Revision", "value": {"type": "integer", "value": 3}}
                    ],
                    "pdfaExtensions": "always",
                    "syncDcSubject": false
                }),
            )
            .unwrap();
        assert_eq!(r["author"], "Jane Doe; José García");
        assert_eq!(r["trapped"], "false");
        assert_eq!(r["copyrightStatus"], "copyrighted");
        assert_eq!(r["rating"], 4);
        assert_eq!(r["customProperties"]["Project Code"], "PX-42");
        assert_eq!(r["syncDcSubject"], false);
        assert_eq!(s.execute("file.info.get", &json!({})).unwrap(), r);
    }

    #[test]
    fn file_info_is_one_undo_step_and_survives_a_save() {
        let mut s = session();
        let steps = |s: &Session| s.doc().unwrap().history.undo.len();
        let before = steps(&s);
        s.execute("file.info", &json!({"documentTitle": "Spring Catalog", "keywords": ["spring"]})).unwrap();
        assert_eq!(steps(&s), before + 1);
        s.execute("file.info", &json!({"documentTitle": "Spring Catalog"})).unwrap();
        s.execute("file.info", &json!({})).unwrap();
        assert_eq!(steps(&s), before + 1, "no change, no undo step");
        let saved = s.execute("file.serialize", &json!({})).unwrap();
        let mut t = Session::new();
        t.execute("file.openBytes", &json!({"name": "a.designcraft", "base64": saved["base64"]})).unwrap();
        assert_eq!(t.doc().unwrap().doc.file_info.document_title, "Spring Catalog", "saved with the document");
        s.execute("edit.undo", &json!({})).unwrap();
        assert!(s.doc().unwrap().doc.file_info.is_empty());
    }

    #[test]
    fn file_info_get_leaves_a_data_merge_preview_on() {
        let mut s = Session::new();
        s.execute("file.new", &json!({})).unwrap();
        let frame = s.execute("frame.create", &json!({"rect": [36, 36, 100, 100], "content": "text", "text": ""})).unwrap();
        let story = frame["story"].as_u64().unwrap();
        s.execute("data.source.select", &json!({"bytes": crate::cmd::base64_encode(b"x\nAda\n"), "name": "people.csv"})).unwrap();
        s.execute("data.placeholder.add", &json!({"field": "x", "story": story, "at": 0})).unwrap();
        s.execute("file.info", &json!({"author": "Ana Ruiz"})).unwrap();
        s.execute("data.preview", &json!({"record": 1})).unwrap();
        let r = s.execute("file.info.get", &json!({})).unwrap();
        assert_eq!(r["author"], "Ana Ruiz");
        assert!(s.doc().unwrap().preview_stash.is_some(), "the preview stays on");
        s.execute("file.info", &json!({})).unwrap();
        assert!(s.doc().unwrap().preview_stash.is_none(), "file.info is an edit, so it ends the preview");
    }

    #[test]
    fn file_info_refuses_bad_fields() {
        let mut s = session();
        for p in [
            json!({"title": "x"}),
            json!({"author": 3}),
            json!({"keywords": [1]}),
            json!({"keywords": {"a": 1}}),
            json!({"rating": 6}),
            json!({"rating": -2}),
            json!({"creationDate": "not-a-date"}),
            json!({"customProperties": {"Title": "clash"}}),
            json!({"customNamespaces": {"dc": "https://example.com"}}),
            json!({"xmpCustomProperties": [{"prefix": "acme", "name": "Key", "value": {"type": "text", "value": "v"}}]}),
        ] {
            assert!(s.execute("file.info", &p).is_err(), "{p}");
        }
        assert!(s.doc().unwrap().doc.file_info.is_empty(), "a refused call changes nothing");
        s.execute("file.info", &json!({"author": "Ana Ruiz"})).unwrap();
        for p in [json!(3), json!("author"), json!(true), json!(["author"])] {
            let e = s.execute("file.info", &p).unwrap_err().to_string();
            assert!(e.contains("must be an object"), "{p}: {e}");
        }
        assert_eq!(s.execute("file.info", &serde_json::Value::Null).unwrap()["author"], "Ana Ruiz");
    }

    #[test]
    fn pdf_and_epub_export_take_the_file_info() {
        let mut s = session();
        s.execute("file.info", &json!({"documentTitle": "Spring Catalog", "author": "Ana Ruiz", "keywords": ["spring", "shoes"]})).unwrap();
        let r = s.execute("file.exportPdf", &json!({})).unwrap();
        let pdf = crate::cmd::base64_decode(r["base64"].as_str().unwrap());
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Title(Spring Catalog)") && text.contains("/Author(Ana Ruiz)"), "PDF metadata");
        let r = s.execute("file.exportPdf", &json!({"title": "Proof"})).unwrap();
        let pdf = crate::cmd::base64_decode(r["base64"].as_str().unwrap());
        assert!(String::from_utf8_lossy(&pdf).contains("/Title(Proof)"), "a title given to the export wins");
        for (cmd, opf_path) in [("file.exportEpub", "OEBPS/content.opf"), ("file.exportFixedEpub", "OEBPS/content.opf")] {
            let r = s.execute(cmd, &json!({})).unwrap();
            let epub = crate::cmd::base64_decode(r["base64"].as_str().unwrap());
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
            let mut opf = String::new();
            std::io::Read::read_to_string(&mut z.by_name(opf_path).unwrap(), &mut opf).unwrap();
            assert!(opf.contains("<dc:title>Spring Catalog</dc:title>") && opf.contains("<dc:creator>Ana Ruiz</dc:creator>"), "{cmd}: {opf}");
        }
    }
}
