use std::collections::BTreeMap;

use craft_pdf::syntax::Pdf;
use craft_pdf::syntax::object::{Dict, ObjectIdentifier, Stream};
use designcraft_doc::file_info::{
    CopyrightStatus, CustomXmpValue, FileInfo, MetadataDate, PdfAExtensionMode, TrappedStatus, escape_pdfx_key, normalize_doi,
};

use super::{Document, Metadata, Standard, krilla};
use crate::PdfError;
use crate::optional_content::{append_with, edited_with, trailer_at, trailer_size};
use crate::transitions::{int_after, rfind};

const DC_NS: &str = "http://purl.org/dc/elements/1.1/";
const PDF_NS: &str = "http://ns.adobe.com/pdf/1.3/";
const XMP_NS: &str = "http://ns.adobe.com/xap/1.0/";
const XMP_RIGHTS_NS: &str = "http://ns.adobe.com/xap/1.0/rights/";
const XMP_MM_NS: &str = "http://ns.adobe.com/xap/1.0/mm/";
const PDFX_NS: &str = "http://ns.adobe.com/pdfx/1.3/";
const PRISM_NS: &str = "http://prismstandard.org/namespaces/basic/3.0/";
const CC_NS: &str = "http://creativecommons.org/ns#";
const ALI_NS: &str = "http://www.niso.org/schemas/ali/1.0/";
const PDFA_EXTENSION_NS: &str = "http://www.aiim.org/pdfa/ns/extension/";
const PDFA_SCHEMA_NS: &str = "http://www.aiim.org/pdfa/ns/schema#";
const PDFA_PROPERTY_NS: &str = "http://www.aiim.org/pdfa/ns/property#";

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn now_unix() -> Option<i64> {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now().duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs() as i64)
}

#[cfg(target_arch = "wasm32")]
pub(super) fn now_unix() -> Option<i64> {
    None
}

pub(super) fn export_time() -> Option<i64> {
    pinned_or(|name| std::env::var(name).ok(), now_unix)
}

fn pinned_or(get: impl Fn(&str) -> Option<String>, clock: impl Fn() -> Option<i64>) -> Option<i64> {
    let pinned = get("SOURCE_DATE_EPOCH").and_then(|v| v.trim().parse::<i64>().ok()).filter(|secs| PDF_DATES.contains(secs));
    pinned.or_else(clock)
}

const PDF_DATES: std::ops::RangeInclusive<i64> = 0..=253_402_300_799;

pub(super) fn file_info_metadata(doc: &Document, title: Option<&str>, author: Option<&str>) -> Metadata {
    let info = &doc.file_info;
    let description = info.description.trim();
    let creator = if info.creator_tool.trim().is_empty() { "DesignCraft" } else { info.creator_tool.trim() };
    let producer = if info.producer.trim().is_empty() { "DesignCraft" } else { info.producer.trim() };
    let authors = match author {
        Some(a) => vec![a.to_string()],
        None => info.authors_list(),
    };
    Metadata {
        creator: creator.into(),
        producer: producer.into(),
        title: Some(title.unwrap_or_else(|| doc.metadata_title()).to_string()),
        authors,
        description: (!description.is_empty()).then(|| description.to_string()),
        keywords: info.keywords.clone(),
        created: None,
        modified: None,
    }
}

pub(super) fn date_time(t: i64) -> krilla::metadata::DateTime {
    let c = civil(t);
    krilla::metadata::DateTime::new(c.0.clamp(0, 9999) as u16)
        .month(c.1)
        .day(c.2)
        .hour(c.3)
        .minute(c.4)
        .second(c.5)
        .utc_offset_hour(0)
        .utc_offset_minute(0)
}

pub(crate) fn civil(t: i64) -> (i64, u8, u8, u8, u8, u8) {
    use chrono::{Datelike, Timelike};
    let (y, t) = designcraft_doc::time::utc_parts(t, 0);
    (y, t.month() as u8, t.day() as u8, t.hour() as u8, t.minute() as u8, t.second() as u8)
}

pub(super) fn apply_extended_metadata(bytes: &[u8], doc: &Document, standard: Standard, title_override: Option<&str>) -> Option<Vec<u8>> {
    let info = &doc.file_info;
    if !info.has_extended_pdf_metadata() {
        return Some(bytes.to_vec());
    }
    let pdf = Pdf::new(bytes.to_vec()).ok()?;
    let root = pdf.xref().root_id();
    let catalog = pdf.xref().get::<Dict<'_>>(root)?;
    let damaged = || PdfError::Write("metadata update failed".into());
    let encrypted = || PdfError::Write("encrypted PDF".into());
    let mut next_obj = trailer_size(bytes, damaged, encrypted).ok()?;

    let mut changes: Vec<(ObjectIdentifier, Vec<u8>)> = Vec::new();
    let mut catalog_replacements: Vec<(&[u8], Vec<u8>)> = Vec::new();

    if let Some(lang) = info.languages.first().map(|s| s.trim()).filter(|s| !s.is_empty()) {
        catalog_replacements.push((b"Lang", encode_pdf_text_string(lang)));
    }

    let created_date = parse_opt_date(&info.creation_date);
    let modified_date = parse_opt_date(&info.modification_date);
    let effective_trapped = match info.trapped {
        TrappedStatus::Unset => None,
        TrappedStatus::Unknown if standard.is_pdfx() => None,
        other => Some(other),
    };

    if let Some(info_id) = find_info_ref(bytes)
        && let Some(info_dict) = pdf.xref().get::<Dict<'_>>(info_id)
    {
        let mut info_owned: Vec<(Vec<u8>, Vec<u8>)> = Vec::new();
        if let Some(ref d) = created_date {
            info_owned.push((b"CreationDate".to_vec(), encode_pdf_ascii_literal(&d.to_pdf_string())));
        }
        if let Some(ref d) = modified_date {
            info_owned.push((b"ModDate".to_vec(), encode_pdf_ascii_literal(&d.to_pdf_string())));
        }
        if let Some(trapped) = effective_trapped
            && let Some(name) = trapped.as_pdf_name()
        {
            info_owned.push((b"Trapped".to_vec(), name.as_bytes().to_vec()));
        }
        for (k, v) in &info.custom_properties {
            let key = k.trim();
            if !key.is_empty() {
                info_owned.push((encode_pdf_name(key), encode_pdf_text_string(v)));
            }
        }
        if !info_owned.is_empty() {
            let refs: Vec<(&[u8], &[u8])> = info_owned.iter().map(|(k, v)| (k.as_slice(), v.as_slice())).collect();
            let updated_info = edited_with(&info_dict, &refs, damaged).ok()?;
            changes.push((info_id, updated_info));
        }
    }

    let existing_meta_id = catalog.get_ref(b"Metadata").map(ObjectIdentifier::from);
    let existing_xml = catalog
        .get::<Stream<'_>>(b"Metadata")
        .and_then(|s| s.decoded().ok())
        .map(|b| String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string())
        .filter(|s| s.contains("</rdf:RDF>"));

    let base_xml = existing_xml.unwrap_or_else(empty_xmp_packet);
    let title = title_override.unwrap_or_else(|| doc.metadata_title());
    let updated_xml = merge_xmp(&base_xml, info, title, standard, created_date.as_ref(), modified_date.as_ref(), effective_trapped);

    if updated_xml != base_xml || existing_meta_id.is_none() {
        let meta_id = match existing_meta_id {
            Some(id) => id,
            None => {
                let id = ObjectIdentifier::new(next_obj, 0);
                next_obj += 1;
                catalog_replacements.push((b"Metadata", format!("{} {} R", id.obj_number, id.gen_number).into_bytes()));
                id
            }
        };
        let mut stream_obj = format!("<</Type /Metadata /Subtype /XML /Length {}>>\nstream\n", updated_xml.len()).into_bytes();
        stream_obj.extend_from_slice(updated_xml.as_bytes());
        stream_obj.extend_from_slice(b"\nendstream");
        changes.push((meta_id, stream_obj));
    }

    if !catalog_replacements.is_empty() {
        let refs: Vec<(&[u8], &[u8])> = catalog_replacements.iter().map(|(k, v)| (*k, v.as_slice())).collect();
        let updated_cat = edited_with(&catalog, &refs, damaged).ok()?;
        changes.push((root, updated_cat));
    }

    if changes.is_empty() {
        return Some(bytes.to_vec());
    }
    let _ = next_obj;
    append_with(bytes, &changes, Some(root), damaged, encrypted).ok()
}

fn find_info_ref(bytes: &[u8]) -> Option<ObjectIdentifier> {
    let tail = bytes.get(rfind(bytes, b"startxref")?..)?;
    let mut offset = int_after(&String::from_utf8_lossy(tail), "startxref");
    let mut seen = std::collections::HashSet::new();
    for _ in 0..32 {
        let at = offset.filter(|at| seen.insert(*at))?;
        let trailer = trailer_at(bytes, at)?;
        if let Some(r) = trailer.get_ref(b"Info") {
            return Some(r.into());
        }
        offset = trailer.get::<usize>(b"Prev");
    }
    None
}

fn parse_opt_date(s: &str) -> Option<MetadataDate> {
    let trimmed = s.trim();
    if trimmed.is_empty() { None } else { MetadataDate::parse(trimmed).ok() }
}

fn empty_xmp_packet() -> String {
    "<?xpacket begin=\"\u{FEFF}\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n\
     <x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n\
     <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n\
     </rdf:RDF>\n\
     </x:xmpmeta>\n\
     <?xpacket end=\"w\"?>"
        .to_string()
}

struct XmpBuilder {
    xml: String,
    ns_map: BTreeMap<String, String>,
    body: String,
}

impl XmpBuilder {
    fn new(base: &str) -> Self {
        Self { xml: base.to_string(), ns_map: BTreeMap::new(), body: String::new() }
    }

    fn push_ns(&mut self, prefix: &str, uri: &str) {
        self.ns_map.insert(prefix.into(), uri.into());
    }

    fn replace_or_push(&mut self, prefix: &str, uri: &str, tag: &str, element: &str) {
        if !replace_xml_element(&mut self.xml, tag, element) {
            self.push_ns(prefix, uri);
            self.body.push_str(element);
        }
    }

    fn push_opt_text(&mut self, prefix: &str, uri: &str, tag: &str, val: &str) {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            self.push_ns(prefix, uri);
            self.body.push_str(&format_text(tag, trimmed));
        }
    }

    fn push_bag(&mut self, prefix: &str, uri: &str, tag: &str, items: &[String]) {
        if !items.is_empty() {
            self.push_ns(prefix, uri);
            self.body.push_str(&format_bag(tag, items));
        }
    }

    fn write_dublin_core(&mut self, info: &FileInfo, title: &str, license_is_url: bool, pub_date_iso: Option<&str>) {
        if !info.title_lang.is_empty() {
            let map = lang_map_with_default(title.trim(), &info.title_lang, false);
            self.replace_or_push("dc", DC_NS, "dc:title", &format_lang_alt("dc:title", &map));
        }
        if !info.description_lang.is_empty() {
            let map = lang_map_with_default(info.description.trim(), &info.description_lang, true);
            self.replace_or_push("dc", DC_NS, "dc:description", &format_lang_alt("dc:description", &map));
        }
        if info.sync_dc_subject && !info.keywords.is_empty() {
            self.replace_or_push("dc", DC_NS, "dc:subject", &format_bag("dc:subject", &info.keywords));
        }
        let rights_default = if !info.copyright_notice.trim().is_empty() {
            info.copyright_notice.trim()
        } else if !license_is_url {
            info.copyright_info_url.trim()
        } else {
            ""
        };
        let rights_map = lang_map_with_default(rights_default, &info.rights_lang, true);
        if !rights_map.is_empty() {
            self.replace_or_push("dc", DC_NS, "dc:rights", &format_lang_alt("dc:rights", &rights_map));
        }
        if !info.languages.is_empty() {
            self.replace_or_push("dc", DC_NS, "dc:language", &format_bag("dc:language", &info.languages));
        }
        self.push_bag("dc", DC_NS, "dc:publisher", &info.publishers);
        self.push_bag("dc", DC_NS, "dc:contributor", &info.contributors);
        let ident = if !info.identifier.trim().is_empty() {
            info.identifier.trim().to_string()
        } else if !info.doi.trim().is_empty() {
            format!("doi:{}", normalize_doi(&info.doi))
        } else {
            String::new()
        };
        self.push_opt_text("dc", DC_NS, "dc:identifier", &ident);
        self.push_opt_text("dc", DC_NS, "dc:source", &info.source);
        self.push_bag("dc", DC_NS, "dc:relation", &info.relations);
        self.push_opt_text("dc", DC_NS, "dc:coverage", &info.coverage);
        self.push_bag("dc", DC_NS, "dc:type", &info.types);
        if let Some(iso) = pub_date_iso {
            self.push_ns("dc", DC_NS);
            self.body.push_str(&format_seq("dc:date", &[iso.to_string()]));
        }
    }

    fn write_pdf_and_xmp_basic(
        &mut self,
        info: &FileInfo,
        created: Option<&MetadataDate>,
        modified: Option<&MetadataDate>,
        trapped: Option<TrappedStatus>,
    ) {
        if let Some(t) = trapped {
            match t.as_xmp_value() {
                Some(val) => self.replace_or_push("pdf", PDF_NS, "pdf:Trapped", &format_text("pdf:Trapped", val)),
                None => remove_xml_element(&mut self.xml, "pdf:Trapped"),
            }
        }
        if let Some(d) = created {
            self.replace_or_push("xmp", XMP_NS, "xmp:CreateDate", &format_text("xmp:CreateDate", &d.to_iso8601()));
        }
        if let Some(d) = modified {
            self.replace_or_push("xmp", XMP_NS, "xmp:ModifyDate", &format_text("xmp:ModifyDate", &d.to_iso8601()));
        }
        self.push_opt_text("xmp", XMP_NS, "xmp:BaseURL", &info.base_url);
        self.push_opt_text("xmp", XMP_NS, "xmp:Label", &info.label);
        if let Some(rating) = info.rating {
            self.push_ns("xmp", XMP_NS);
            self.body.push_str(&format_text("xmp:Rating", &rating.to_string()));
        }
        self.push_opt_text("xmp", XMP_NS, "xmp:Nickname", &info.nickname);
        self.push_bag("xmp", XMP_NS, "xmp:Identifier", &info.xmp_identifiers);
    }

    fn write_rights_and_mm(&mut self, info: &FileInfo, license_is_url: bool) {
        let url_trimmed = info.copyright_info_url.trim();
        let marked = match info.copyright_status {
            CopyrightStatus::Unknown if license_is_url => {
                let lower = url_trimmed.to_ascii_lowercase();
                Some(!(lower.contains("/publicdomain/") || lower.contains("/zero/")))
            }
            status => status.as_marked(),
        };
        if let Some(m) = marked {
            self.push_ns("xmpRights", XMP_RIGHTS_NS);
            self.body.push_str(&format_text("xmpRights:Marked", if m { "True" } else { "False" }));
        }
        if license_is_url {
            self.push_opt_text("xmpRights", XMP_RIGHTS_NS, "xmpRights:WebStatement", url_trimmed);
        }
        let usage_map = lang_map_with_default(info.usage_terms.trim(), &info.usage_terms_lang, true);
        if !usage_map.is_empty() {
            self.push_ns("xmpRights", XMP_RIGHTS_NS);
            self.body.push_str(&format_lang_alt("xmpRights:UsageTerms", &usage_map));
        }
        self.push_bag("xmpRights", XMP_RIGHTS_NS, "xmpRights:Owner", &info.owners);
        self.push_opt_text("xmpRights", XMP_RIGHTS_NS, "xmpRights:Certificate", &info.certificate);
        self.push_opt_text("xmpMM", XMP_MM_NS, "xmpMM:OriginalDocumentID", &info.original_document_id);
        if !info.version_id.trim().is_empty() {
            self.replace_or_push("xmpMM", XMP_MM_NS, "xmpMM:VersionID", &format_text("xmpMM:VersionID", info.version_id.trim()));
        }
    }

    fn write_prism(&mut self, info: &FileInfo, pub_date_iso: Option<&str>) -> Vec<(&'static str, &'static str)> {
        if !info.has_prism() {
            return Vec::new();
        }
        let mut props = Vec::new();
        self.push_ns("prism", PRISM_NS);
        let agg = if !info.aggregation_type.trim().is_empty() {
            info.aggregation_type.trim()
        } else if !info.publication_name.trim().is_empty() {
            "journal"
        } else {
            ""
        };
        let doi = if info.doi.trim().is_empty() { String::new() } else { normalize_doi(&info.doi) };
        let scalars: [(&str, &str, &str); 14] = [
            ("publicationName", "Text", info.publication_name.trim()),
            ("aggregationType", "Text", agg),
            ("section", "Text", info.section.trim()),
            ("doi", "Text", &doi),
            ("url", "URL", info.url.trim()),
            ("issn", "Text", info.issn.trim()),
            ("eIssn", "Text", info.e_issn.trim()),
            ("isbn", "Text", info.isbn.trim()),
            ("volume", "Text", info.volume.trim()),
            ("number", "Text", info.issue.trim()),
            ("startingPage", "Text", info.starting_page.trim()),
            ("endingPage", "Text", info.ending_page.trim()),
            ("coverDisplayDate", "Text", info.cover_display_date.trim()),
            ("copyright", "Text", info.copyright_notice.trim()),
        ];
        for (name, vtype, val) in scalars {
            if !val.is_empty() {
                self.body.push_str(&format_text(&format!("prism:{name}"), val));
                props.push((name, vtype));
            }
        }
        if !info.keywords.is_empty() {
            self.body.push_str(&format_bag("prism:keyword", &info.keywords));
            props.push(("keyword", "bag Text"));
        }
        if let Some(iso) = pub_date_iso {
            self.body.push_str(&format_text("prism:coverDate", iso));
            props.push(("coverDate", "Date"));
        }
        props
    }

    fn write_cc_ali_and_custom(&mut self, info: &FileInfo, license_is_url: bool) -> bool {
        let url_trimmed = info.copyright_info_url.trim();
        let has_cc = license_is_url && url_trimmed.to_ascii_lowercase().contains("creativecommons.org");
        if has_cc {
            self.push_ns("cc", CC_NS);
            self.body.push_str(&format!("<cc:license rdf:resource=\"{}\"/>", escape_xml_attr(url_trimmed)));
        }
        if license_is_url || info.free_to_read {
            self.push_ns("ali", ALI_NS);
            if license_is_url {
                self.body.push_str(&format_text("ali:license_ref", url_trimmed));
            }
            if info.free_to_read {
                self.body.push_str("<ali:free_to_read");
                if let Some(d) = parse_opt_date(&info.free_to_read_start_date) {
                    self.body.push_str(&format!(" start_date=\"{}\"", escape_xml_attr(&d.to_iso8601())));
                }
                if let Some(d) = parse_opt_date(&info.free_to_read_end_date) {
                    self.body.push_str(&format!(" end_date=\"{}\"", escape_xml_attr(&d.to_iso8601())));
                }
                self.body.push_str("/>");
            }
        }
        if !info.custom_properties.is_empty() {
            self.push_ns("pdfx", PDFX_NS);
            for (k, v) in &info.custom_properties {
                self.body.push_str(&format_text(&format!("pdfx:{}", escape_pdfx_key(k)), v));
            }
        }
        for prop in &info.xmp_custom_properties {
            let Some(uri) = info.custom_namespaces.get(&prop.prefix) else { continue };
            self.push_ns(&prop.prefix, uri);
            self.body.push_str(&format_custom_xmp_value(&format!("{}:{}", prop.prefix, prop.name), &prop.value));
        }
        has_cc
    }

    fn finish(self) -> String {
        if self.body.is_empty() {
            return self.xml;
        }
        let mut desc = String::from("<rdf:Description rdf:about=\"\"");
        for (prefix, uri) in &self.ns_map {
            desc.push_str(&format!(" xmlns:{prefix}=\"{}\"", escape_xml_attr(uri)));
        }
        desc.push('>');
        desc.push_str(&self.body);
        desc.push_str("</rdf:Description>");
        self.xml.replacen("</rdf:RDF>", &format!("{desc}</rdf:RDF>"), 1)
    }
}

fn lang_map_with_default(default: &str, translations: &BTreeMap<String, String>, fallback_first: bool) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if !default.is_empty() {
        map.insert("x-default".to_string(), default.to_string());
    }
    for (lang, text) in translations {
        map.insert(lang.clone(), text.clone());
    }
    if fallback_first
        && !map.is_empty()
        && !map.contains_key("x-default")
        && let Some(first) = map.values().next().cloned()
    {
        map.insert("x-default".to_string(), first);
    }
    map
}

fn format_custom_xmp_value(qname: &str, value: &CustomXmpValue) -> String {
    match value {
        CustomXmpValue::Text(s) | CustomXmpValue::Url(s) => format_text(qname, s),
        CustomXmpValue::Date(s) => {
            let iso = MetadataDate::parse(s).map(|d| d.to_iso8601()).unwrap_or_else(|_| s.clone());
            format_text(qname, &iso)
        }
        CustomXmpValue::Bool(b) => format_text(qname, if *b { "True" } else { "False" }),
        CustomXmpValue::Integer(n) => format_text(qname, &n.to_string()),
        CustomXmpValue::Seq(items) => format_seq(qname, items),
        CustomXmpValue::Bag(items) => format_bag(qname, items),
        CustomXmpValue::LangAlt(map) => format_lang_alt(qname, map),
    }
}

fn merge_xmp(
    base: &str,
    info: &FileInfo,
    title: &str,
    standard: Standard,
    created: Option<&MetadataDate>,
    modified: Option<&MetadataDate>,
    trapped: Option<TrappedStatus>,
) -> String {
    let url_trimmed = info.copyright_info_url.trim();
    let license_is_url = url_trimmed.starts_with("http://") || url_trimmed.starts_with("https://");
    let pub_date_iso = parse_opt_date(&info.publication_date).map(|d| d.to_iso8601());

    let mut b = XmpBuilder::new(base);
    b.write_dublin_core(info, title, license_is_url, pub_date_iso.as_deref());
    b.write_pdf_and_xmp_basic(info, created, modified, trapped);
    b.write_rights_and_mm(info, license_is_url);
    let prism_props = b.write_prism(info, pub_date_iso.as_deref());
    let has_cc = b.write_cc_ali_and_custom(info, license_is_url);

    let emit_pdfa_ext = match info.pdfa_extensions {
        PdfAExtensionMode::Never => false,
        PdfAExtensionMode::Always => true,
        PdfAExtensionMode::Auto => standard == Standard::PdfA2b || b.xml.contains("pdfaid:part"),
    };
    if emit_pdfa_ext {
        let ext = build_pdfa_extension_schemas(info, &prism_props, has_cc, license_is_url);
        if !ext.is_empty() {
            b.push_ns("pdfaExtension", PDFA_EXTENSION_NS);
            b.push_ns("pdfaSchema", PDFA_SCHEMA_NS);
            b.push_ns("pdfaProperty", PDFA_PROPERTY_NS);
            b.body.push_str(&ext);
        }
    }
    b.finish()
}

fn build_pdfa_extension_schemas(info: &FileInfo, prism_props: &[(&str, &str)], has_cc: bool, has_ali_license: bool) -> String {
    let mut schemas: Vec<(String, String, String, Vec<(String, String, String)>)> = Vec::new();
    if !info.custom_properties.is_empty() {
        let props = info.custom_properties.keys().map(|k| (escape_pdfx_key(k), "Text".to_string(), format!("Custom property {k}"))).collect();
        schemas.push(("Adobe PDFX Custom Properties".into(), PDFX_NS.into(), "pdfx".into(), props));
    }
    let mut by_ns: BTreeMap<String, (String, Vec<(String, String, String)>)> = BTreeMap::new();
    for prop in &info.xmp_custom_properties {
        let Some(uri) = info.custom_namespaces.get(&prop.prefix) else { continue };
        let entry = by_ns.entry(uri.clone()).or_insert_with(|| (prop.prefix.clone(), Vec::new()));
        if !entry.1.iter().any(|(n, _, _)| n == &prop.name) {
            entry.1.push((prop.name.clone(), prop.value.pdfa_value_type().to_string(), format!("Custom property {}:{}", prop.prefix, prop.name)));
        }
    }
    for (uri, (prefix, props)) in by_ns {
        schemas.push((format!("Custom {prefix} schema"), uri, prefix, props));
    }
    if !prism_props.is_empty() {
        let props = prism_props.iter().map(|(n, t)| ((*n).to_string(), (*t).to_string(), format!("PRISM {n}"))).collect();
        schemas.push(("PRISM Basic Metadata".into(), PRISM_NS.into(), "prism".into(), props));
    }
    if has_cc {
        schemas.push((
            "Creative Commons Schema".into(),
            CC_NS.into(),
            "cc".into(),
            vec![("license".into(), "URL".into(), "Creative Commons license URL".into())],
        ));
    }
    if has_ali_license || info.free_to_read {
        let mut props = Vec::new();
        if has_ali_license {
            props.push(("license_ref".into(), "URL".into(), "NISO ALI license reference URI".into()));
        }
        if info.free_to_read {
            props.push(("free_to_read".into(), "Text".into(), "NISO ALI free to read indicator".into()));
        }
        schemas.push(("NISO Access and License Indicators".into(), ALI_NS.into(), "ali".into(), props));
    }
    if schemas.is_empty() {
        return String::new();
    }
    let mut out = String::from("<pdfaExtension:schemas><rdf:Bag>");
    for (name, uri, prefix, props) in schemas {
        out.push_str("<rdf:li rdf:parseType=\"Resource\">");
        out.push_str(&format_text("pdfaSchema:schema", &name));
        out.push_str(&format_text("pdfaSchema:namespaceURI", &uri));
        out.push_str(&format_text("pdfaSchema:prefix", &prefix));
        out.push_str("<pdfaSchema:property><rdf:Seq>");
        for (pname, vtype, desc) in props {
            out.push_str("<rdf:li rdf:parseType=\"Resource\">");
            out.push_str(&format_text("pdfaProperty:name", &pname));
            out.push_str(&format_text("pdfaProperty:valueType", &vtype));
            out.push_str("<pdfaProperty:category>external</pdfaProperty:category>");
            out.push_str(&format_text("pdfaProperty:description", &desc));
            out.push_str("</rdf:li>");
        }
        out.push_str("</rdf:Seq></pdfaSchema:property></rdf:li>");
    }
    out.push_str("</rdf:Bag></pdfaExtension:schemas>");
    out
}

fn replace_xml_element(xml: &mut String, tag: &str, replacement: &str) -> bool {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let Some(start) = xml.find(&open) else { return false };
    let after_tag = start + open.len();
    let Some(next) = xml.as_bytes().get(after_tag).copied() else { return false };
    if next != b'>' && next != b' ' && next != b'/' && next != b'\n' && next != b'\r' && next != b'\t' {
        return false;
    }
    let Some(end_rel) = xml[start..].find(&close) else { return false };
    let end = start + end_rel + close.len();
    xml.replace_range(start..end, replacement);
    true
}

fn remove_xml_element(xml: &mut String, tag: &str) {
    let _ = replace_xml_element(xml, tag, "");
}

fn format_text(tag: &str, value: &str) -> String {
    format!("<{tag}>{}</{tag}>", escape_xml_text(value))
}

fn format_seq(tag: &str, items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut out = format!("<{tag}><rdf:Seq>");
    for item in items {
        out.push_str(&format!("<rdf:li>{}</rdf:li>", escape_xml_text(item)));
    }
    out.push_str(&format!("</rdf:Seq></{tag}>"));
    out
}

fn format_bag(tag: &str, items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let mut out = format!("<{tag}><rdf:Bag>");
    for item in items {
        out.push_str(&format!("<rdf:li>{}</rdf:li>", escape_xml_text(item)));
    }
    out.push_str(&format!("</rdf:Bag></{tag}>"));
    out
}

fn format_lang_alt(tag: &str, map: &BTreeMap<String, String>) -> String {
    if map.is_empty() {
        return String::new();
    }
    let mut out = format!("<{tag}><rdf:Alt>");
    if let Some(default) = map.get("x-default") {
        out.push_str(&format!("<rdf:li xml:lang=\"x-default\">{}</rdf:li>", escape_xml_text(default)));
    }
    for (lang, val) in map {
        if lang == "x-default" {
            continue;
        }
        out.push_str(&format!("<rdf:li xml:lang=\"{}\">{}</rdf:li>", escape_xml_attr(lang), escape_xml_text(val)));
    }
    out.push_str(&format!("</rdf:Alt></{tag}>"));
    out
}

fn escape_xml_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_xml_attr(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn encode_pdf_name(key: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(key.len());
    for b in key.as_bytes() {
        let regular = (0x21..=0x7E).contains(b) && !matches!(b, b'#' | b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%');
        if regular {
            out.push(*b);
        } else {
            out.extend_from_slice(format!("#{b:02X}").as_bytes());
        }
    }
    out
}

fn encode_pdf_ascii_literal(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() + 2);
    out.push(b'(');
    for b in s.bytes() {
        match b {
            b'\\' | b'(' | b')' => {
                out.push(b'\\');
                out.push(b);
            }
            _ => out.push(b),
        }
    }
    out.push(b')');
    out
}

fn encode_pdf_text_string(s: &str) -> Vec<u8> {
    if s.bytes().all(|b| (0x20..=0x7E).contains(&b) || matches!(b, b'\t' | b'\n' | b'\r')) {
        return encode_pdf_ascii_literal(s);
    }
    let mut out = String::from("<FEFF");
    for unit in s.encode_utf16() {
        out.push_str(&format!("{unit:04X}"));
    }
    out.push('>');
    out.into_bytes()
}

#[cfg(test)]
mod export_time_tests {
    use super::pinned_or;

    #[test]
    fn a_pinned_epoch_is_preferred_and_the_clock_answers_otherwise() {
        let env = |v: Option<&'static str>| move |_: &str| v.map(str::to_owned);
        let clock = || Some(1_000_000);
        assert_eq!(pinned_or(env(Some("1791208980")), clock), Some(1_791_208_980), "the variable wins");
        assert_eq!(pinned_or(env(Some("0")), clock), Some(0), "the epoch itself counts");
        assert_eq!(pinned_or(env(Some("  1791208980  ")), clock), Some(1_791_208_980), "spaces around it are allowed");
        assert_eq!(pinned_or(env(Some("253402300799")), clock), Some(253_402_300_799), "the last date a PDF can hold");
        for ignored in [
            None,
            Some(""),
            Some("   "),
            Some("-1"),
            Some("later"),
            Some("1791208980.5"),
            Some("99999999999999999999"),
            Some("253402300800"),
            Some("9223372036854775807"),
        ] {
            assert_eq!(pinned_or(env(ignored), clock), Some(1_000_000), "{ignored:?} leaves it to the clock");
        }
        assert_eq!(pinned_or(env(None), || None), None);
        assert_eq!(pinned_or(env(Some("1791208980")), || None), Some(1_791_208_980), "the variable needs no clock");
        assert_eq!(pinned_or(|name: &str| (name == "TZ").then(|| "1791208980".to_owned()), clock), Some(1_000_000));
    }
}
