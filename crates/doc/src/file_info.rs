use std::collections::BTreeMap;

use chrono::{DateTime, Datelike, NaiveDate, NaiveTime, Timelike};
use serde::{Deserialize, Serialize};

use crate::Document;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TrappedStatus {
    #[default]
    Unset,
    True,
    False,
    Unknown,
}

impl TrappedStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unset => "",
            Self::True => "true",
            Self::False => "false",
            Self::Unknown => "unknown",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "unset" | "none" => Ok(Self::Unset),
            "true" => Ok(Self::True),
            "false" => Ok(Self::False),
            "unknown" => Ok(Self::Unknown),
            other => Err(format!("invalid trapped value `{other}`: expected unset, true, false or unknown")),
        }
    }

    pub fn as_pdf_name(self) -> Option<&'static str> {
        match self {
            Self::Unset => None,
            Self::True => Some("/True"),
            Self::False => Some("/False"),
            Self::Unknown => Some("/Unknown"),
        }
    }

    pub fn as_xmp_value(self) -> Option<&'static str> {
        match self {
            Self::True => Some("True"),
            Self::False => Some("False"),
            Self::Unset | Self::Unknown => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CopyrightStatus {
    #[default]
    Unknown,
    Copyrighted,
    PublicDomain,
}

impl CopyrightStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Copyrighted => "copyrighted",
            Self::PublicDomain => "publicDomain",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "unknown" | "unset" => Ok(Self::Unknown),
            "copyrighted" | "true" => Ok(Self::Copyrighted),
            "publicdomain" | "public_domain" | "public-domain" | "false" => Ok(Self::PublicDomain),
            other => Err(format!("invalid copyrightStatus `{other}`: expected unknown, copyrighted or publicDomain")),
        }
    }

    pub fn as_marked(self) -> Option<bool> {
        match self {
            Self::Unknown => None,
            Self::Copyrighted => Some(true),
            Self::PublicDomain => Some(false),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PdfAExtensionMode {
    #[default]
    Auto,
    Always,
    Never,
}

impl PdfAExtensionMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Never => "never",
        }
    }

    pub fn parse(s: &str) -> Result<Self, String> {
        match s.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Ok(Self::Auto),
            "always" => Ok(Self::Always),
            "never" => Ok(Self::Never),
            other => Err(format!("invalid pdfaExtensions `{other}`: expected auto, always or never")),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "camelCase")]
pub enum CustomXmpValue {
    Text(String),
    Seq(Vec<String>),
    Bag(Vec<String>),
    LangAlt(BTreeMap<String, String>),
    Bool(bool),
    Integer(i64),
    Date(String),
    Url(String),
}

impl CustomXmpValue {
    pub fn kind_id(&self) -> &'static str {
        match self {
            Self::Text(_) => "text",
            Self::Seq(_) => "seq",
            Self::Bag(_) => "bag",
            Self::LangAlt(_) => "langAlt",
            Self::Bool(_) => "bool",
            Self::Integer(_) => "integer",
            Self::Date(_) => "date",
            Self::Url(_) => "url",
        }
    }

    pub fn pdfa_value_type(&self) -> &'static str {
        match self {
            Self::Text(_) => "Text",
            Self::Seq(_) => "seq Text",
            Self::Bag(_) => "bag Text",
            Self::LangAlt(_) => "Lang Alt",
            Self::Bool(_) => "Boolean",
            Self::Integer(_) => "Integer",
            Self::Date(_) => "Date",
            Self::Url(_) => "URL",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomXmpProperty {
    pub prefix: String,
    pub name: String,
    pub value: CustomXmpValue,
}

fn default_true() -> bool {
    true
}

fn is_true(v: &bool) -> bool {
    *v
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FileInfo {
    pub document_title: String,
    pub author: String,
    pub description: String,
    pub keywords: Vec<String>,
    pub copyright_notice: String,
    pub copyright_info_url: String,

    pub title_lang: BTreeMap<String, String>,
    pub description_lang: BTreeMap<String, String>,
    pub languages: Vec<String>,
    pub creator_tool: String,
    pub producer: String,
    pub creation_date: String,
    pub modification_date: String,
    pub trapped: TrappedStatus,

    pub copyright_status: CopyrightStatus,
    pub rights_lang: BTreeMap<String, String>,
    pub usage_terms: String,
    pub usage_terms_lang: BTreeMap<String, String>,
    pub owners: Vec<String>,
    pub certificate: String,
    pub free_to_read: bool,
    pub free_to_read_start_date: String,
    pub free_to_read_end_date: String,

    pub publication_name: String,
    pub aggregation_type: String,
    pub section: String,
    pub publishers: Vec<String>,
    pub doi: String,
    pub url: String,
    pub issn: String,
    pub e_issn: String,
    pub isbn: String,
    pub volume: String,
    pub issue: String,
    pub starting_page: String,
    pub ending_page: String,
    pub publication_date: String,
    pub cover_display_date: String,

    pub contributors: Vec<String>,
    pub identifier: String,
    pub source: String,
    pub relations: Vec<String>,
    pub coverage: String,
    pub types: Vec<String>,
    pub base_url: String,
    pub label: String,
    pub rating: Option<i8>,
    pub nickname: String,
    pub xmp_identifiers: Vec<String>,
    pub original_document_id: String,
    pub version_id: String,

    pub custom_properties: BTreeMap<String, String>,
    pub custom_namespaces: BTreeMap<String, String>,
    pub xmp_custom_properties: Vec<CustomXmpProperty>,

    pub pdfa_extensions: PdfAExtensionMode,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub sync_dc_subject: bool,
}

impl Default for FileInfo {
    fn default() -> Self {
        Self {
            document_title: String::new(),
            author: String::new(),
            description: String::new(),
            keywords: Vec::new(),
            copyright_notice: String::new(),
            copyright_info_url: String::new(),
            title_lang: BTreeMap::new(),
            description_lang: BTreeMap::new(),
            languages: Vec::new(),
            creator_tool: String::new(),
            producer: String::new(),
            creation_date: String::new(),
            modification_date: String::new(),
            trapped: TrappedStatus::Unset,
            copyright_status: CopyrightStatus::Unknown,
            rights_lang: BTreeMap::new(),
            usage_terms: String::new(),
            usage_terms_lang: BTreeMap::new(),
            owners: Vec::new(),
            certificate: String::new(),
            free_to_read: false,
            free_to_read_start_date: String::new(),
            free_to_read_end_date: String::new(),
            publication_name: String::new(),
            aggregation_type: String::new(),
            section: String::new(),
            publishers: Vec::new(),
            doi: String::new(),
            url: String::new(),
            issn: String::new(),
            e_issn: String::new(),
            isbn: String::new(),
            volume: String::new(),
            issue: String::new(),
            starting_page: String::new(),
            ending_page: String::new(),
            publication_date: String::new(),
            cover_display_date: String::new(),
            contributors: Vec::new(),
            identifier: String::new(),
            source: String::new(),
            relations: Vec::new(),
            coverage: String::new(),
            types: Vec::new(),
            base_url: String::new(),
            label: String::new(),
            rating: None,
            nickname: String::new(),
            xmp_identifiers: Vec::new(),
            original_document_id: String::new(),
            version_id: String::new(),
            custom_properties: BTreeMap::new(),
            custom_namespaces: BTreeMap::new(),
            xmp_custom_properties: Vec::new(),
            pdfa_extensions: PdfAExtensionMode::Auto,
            sync_dc_subject: true,
        }
    }
}

impl FileInfo {
    pub fn is_empty(&self) -> bool {
        *self == FileInfo::default()
    }

    pub fn authors_list(&self) -> Vec<String> {
        parse_semicolon_list(&self.author)
    }

    pub fn has_prism(&self) -> bool {
        !self.publication_name.trim().is_empty()
            || !self.aggregation_type.trim().is_empty()
            || !self.section.trim().is_empty()
            || !self.doi.trim().is_empty()
            || !self.url.trim().is_empty()
            || !self.issn.trim().is_empty()
            || !self.e_issn.trim().is_empty()
            || !self.isbn.trim().is_empty()
            || !self.volume.trim().is_empty()
            || !self.issue.trim().is_empty()
            || !self.starting_page.trim().is_empty()
            || !self.ending_page.trim().is_empty()
            || !self.publication_date.trim().is_empty()
            || !self.cover_display_date.trim().is_empty()
    }

    pub fn has_extended_pdf_metadata(&self) -> bool {
        !self.title_lang.is_empty()
            || !self.description_lang.is_empty()
            || !self.languages.is_empty()
            || !self.creation_date.trim().is_empty()
            || !self.modification_date.trim().is_empty()
            || self.trapped != TrappedStatus::Unset
            || self.copyright_status != CopyrightStatus::Unknown
            || !self.copyright_notice.trim().is_empty()
            || !self.copyright_info_url.trim().is_empty()
            || !self.rights_lang.is_empty()
            || !self.usage_terms.trim().is_empty()
            || !self.usage_terms_lang.is_empty()
            || !self.owners.is_empty()
            || !self.certificate.trim().is_empty()
            || self.free_to_read
            || self.has_prism()
            || !self.publishers.is_empty()
            || !self.contributors.is_empty()
            || !self.identifier.trim().is_empty()
            || !self.source.trim().is_empty()
            || !self.relations.is_empty()
            || !self.coverage.trim().is_empty()
            || !self.types.is_empty()
            || !self.base_url.trim().is_empty()
            || !self.label.trim().is_empty()
            || self.rating.is_some()
            || !self.nickname.trim().is_empty()
            || !self.xmp_identifiers.is_empty()
            || !self.original_document_id.trim().is_empty()
            || !self.version_id.trim().is_empty()
            || !self.custom_properties.is_empty()
            || !self.xmp_custom_properties.is_empty()
            || (self.sync_dc_subject && !self.keywords.is_empty())
            || self.pdfa_extensions == PdfAExtensionMode::Always
    }
}

pub const STANDARD_INFO_KEYS: [&str; 9] = ["Title", "Author", "Subject", "Keywords", "Creator", "Producer", "CreationDate", "ModDate", "Trapped"];

pub const RESERVED_XMP_PREFIXES: [&str; 18] = [
    "rdf",
    "xml",
    "x",
    "dc",
    "pdf",
    "xmp",
    "xmpRights",
    "xmpMM",
    "pdfx",
    "prism",
    "cc",
    "ali",
    "pdfaid",
    "pdfaExtension",
    "pdfaSchema",
    "pdfaProperty",
    "pdfaType",
    "pdfaField",
];

pub fn validate_custom_info_key(key: &str) -> Result<(), String> {
    let key = key.trim();
    if key.is_empty() {
        return Err("custom property key cannot be empty".into());
    }
    if STANDARD_INFO_KEYS.contains(&key) {
        return Err(format!("custom key `{key}` collides with a standard PDF Info field"));
    }
    for ch in key.chars() {
        let code = ch as u32;
        if code < 0x20 || code == 0x7F {
            return Err(format!("custom key `{key}` contains control character U+{code:04X}"));
        }
    }
    Ok(())
}

pub fn validate_custom_namespace(prefix: &str, uri: &str) -> Result<(), String> {
    if !is_valid_xml_ncname(prefix) {
        return Err(format!("invalid namespace prefix `{prefix}`: must be a valid XML NCName"));
    }
    if RESERVED_XMP_PREFIXES.contains(&prefix) {
        return Err(format!("namespace prefix `{prefix}` is reserved"));
    }
    if uri.trim().is_empty() {
        return Err(format!("namespace URI for `{prefix}` cannot be empty"));
    }
    Ok(())
}

pub fn normalize_doi(raw: &str) -> String {
    let trimmed = raw.trim();
    for prefix in ["https://doi.org/", "http://doi.org/", "https://dx.doi.org/", "http://dx.doi.org/", "doi:", "DOI:"] {
        if let Some(rest) = trimmed.strip_prefix(prefix) {
            return rest.trim().to_string();
        }
    }
    trimmed.to_string()
}

pub fn escape_pdfx_key(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    for (idx, ch) in key.chars().enumerate() {
        let valid = if idx == 0 { is_ncname_start_char(ch) } else { is_ncname_char(ch) };
        if valid && ch != '\u{2182}' {
            out.push(ch);
        } else {
            let mut buf = [0u16; 2];
            for unit in ch.encode_utf16(&mut buf) {
                out.push('\u{2182}');
                out.push_str(&format!("{unit:04X}"));
            }
        }
    }
    out
}

pub fn is_valid_xml_ncname(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    is_ncname_start_char(first) && chars.all(is_ncname_char)
}

fn is_ncname_start_char(c: char) -> bool {
    matches!(
        c,
        'A'..='Z'
            | '_'
            | 'a'..='z'
            | '\u{C0}'..='\u{D6}'
            | '\u{D8}'..='\u{F6}'
            | '\u{F8}'..='\u{2FF}'
            | '\u{370}'..='\u{37D}'
            | '\u{37F}'..='\u{1FFF}'
            | '\u{200C}'..='\u{200D}'
            | '\u{2070}'..='\u{218F}'
            | '\u{2C00}'..='\u{2FEF}'
            | '\u{3001}'..='\u{D7FF}'
            | '\u{F900}'..='\u{FDCF}'
            | '\u{FDF0}'..='\u{FFFD}'
            | '\u{10000}'..='\u{EFFFF}'
    )
}

fn is_ncname_char(c: char) -> bool {
    is_ncname_start_char(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{0300}'..='\u{036F}' | '\u{203F}'..='\u{2040}')
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatePrecision {
    Year,
    YearMonth,
    Date,
    DateHour,
    DateHourMinute,
    DateHourMinuteSecond,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateTimezone {
    None,
    Utc,
    Offset(i32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetadataDate {
    pub year: i32,
    pub month: u32,
    pub day: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub precision: DatePrecision,
    pub timezone: DateTimezone,
}

impl MetadataDate {
    pub fn parse(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err("date cannot be empty".into());
        }
        if trimmed.starts_with("D:") || trimmed.starts_with("d:") {
            return Self::parse_pdf(trimmed);
        }
        if let Ok(dt) = Self::parse_iso8601(trimmed) {
            return Ok(dt);
        }
        Err(format!("invalid date `{input}`: expected ISO 8601 (YYYY-MM-DD or YYYY-MM-DDTHH:MM:SSZ) or PDF date (D:YYYYMMDDHHmmSSZ)"))
    }

    fn parse_pdf(input: &str) -> Result<Self, String> {
        let rest = input.strip_prefix("D:").or_else(|| input.strip_prefix("d:")).unwrap_or(input);
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        if !(4..=14).contains(&digits) || (digits > 4 && (digits - 4) % 2 != 0) {
            return Err(format!("invalid PDF date `{input}`"));
        }
        let num = |a: usize, b: usize| rest[a..b].parse::<u32>().map_err(|_| format!("invalid PDF date `{input}`"));
        let year = rest[0..4].parse::<i32>().map_err(|_| format!("invalid PDF date `{input}`"))?;
        let month = if digits >= 6 { num(4, 6)? } else { 1 };
        let day = if digits >= 8 { num(6, 8)? } else { 1 };
        let hour = if digits >= 10 { num(8, 10)? } else { 0 };
        let minute = if digits >= 12 { num(10, 12)? } else { 0 };
        let second = if digits >= 14 { num(12, 14)? } else { 0 };
        let precision = match digits {
            4 => DatePrecision::Year,
            6 => DatePrecision::YearMonth,
            8 => DatePrecision::Date,
            10 => DatePrecision::DateHour,
            12 => DatePrecision::DateHourMinute,
            _ => DatePrecision::DateHourMinuteSecond,
        };
        validate_date_parts(year, month, day, hour, minute, second, input)?;
        let timezone = parse_pdf_tz(&rest[digits..], input)?;
        Ok(Self { year, month, day, hour, minute, second, precision, timezone })
    }

    fn parse_iso8601(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        if trimmed.len() == 4 && trimmed.bytes().all(|b| b.is_ascii_digit()) {
            let year: i32 = trimmed.parse().map_err(|_| format!("invalid date `{input}`"))?;
            validate_date_parts(year, 1, 1, 0, 0, 0, input)?;
            return Ok(Self { year, month: 1, day: 1, hour: 0, minute: 0, second: 0, precision: DatePrecision::Year, timezone: DateTimezone::None });
        }
        if trimmed.len() == 7 && &trimmed[4..5] == "-" {
            let year: i32 = trimmed[0..4].parse().map_err(|_| format!("invalid date `{input}`"))?;
            let month: u32 = trimmed[5..7].parse().map_err(|_| format!("invalid date `{input}`"))?;
            validate_date_parts(year, month, 1, 0, 0, 0, input)?;
            return Ok(Self {
                year,
                month,
                day: 1,
                hour: 0,
                minute: 0,
                second: 0,
                precision: DatePrecision::YearMonth,
                timezone: DateTimezone::None,
            });
        }
        if trimmed.len() == 10 && &trimmed[4..5] == "-" && &trimmed[7..8] == "-" {
            let year: i32 = trimmed[0..4].parse().map_err(|_| format!("invalid date `{input}`"))?;
            let month: u32 = trimmed[5..7].parse().map_err(|_| format!("invalid date `{input}`"))?;
            let day: u32 = trimmed[8..10].parse().map_err(|_| format!("invalid date `{input}`"))?;
            validate_date_parts(year, month, day, 0, 0, 0, input)?;
            return Ok(Self { year, month, day, hour: 0, minute: 0, second: 0, precision: DatePrecision::Date, timezone: DateTimezone::None });
        }
        let normalized = if trimmed.len() > 10 && trimmed.as_bytes()[10] == b' ' {
            let mut s = trimmed.to_string();
            s.replace_range(10..11, "T");
            s
        } else {
            trimmed.to_string()
        };
        if let Ok(dt) = DateTime::parse_from_rfc3339(&normalized) {
            let offset_secs = dt.offset().local_minus_utc();
            let timezone = if normalized.ends_with('Z') || normalized.ends_with('z') { DateTimezone::Utc } else { DateTimezone::Offset(offset_secs) };
            return Ok(Self {
                year: dt.year(),
                month: dt.month(),
                day: dt.day(),
                hour: dt.hour(),
                minute: dt.minute(),
                second: dt.second(),
                precision: DatePrecision::DateHourMinuteSecond,
                timezone,
            });
        }
        let (date_part, time_tz) =
            normalized.split_once('T').or_else(|| normalized.split_once('t')).ok_or_else(|| format!("invalid date `{input}`"))?;
        if date_part.len() != 10 || &date_part[4..5] != "-" || &date_part[7..8] != "-" {
            return Err(format!("invalid date `{input}`"));
        }
        let year: i32 = date_part[0..4].parse().map_err(|_| format!("invalid date `{input}`"))?;
        let month: u32 = date_part[5..7].parse().map_err(|_| format!("invalid date `{input}`"))?;
        let day: u32 = date_part[8..10].parse().map_err(|_| format!("invalid date `{input}`"))?;
        let (time_part, timezone) = split_iso_tz(time_tz, input)?;
        let time_core = time_part.split('.').next().unwrap_or(time_part);
        let parts: Vec<&str> = time_core.split(':').collect();
        let (hour, minute, second, precision) = match parts.as_slice() {
            [h, m] if h.len() == 2 && m.len() == 2 => (
                h.parse::<u32>().map_err(|_| format!("invalid date `{input}`"))?,
                m.parse::<u32>().map_err(|_| format!("invalid date `{input}`"))?,
                0,
                DatePrecision::DateHourMinute,
            ),
            [h, m, s] if h.len() == 2 && m.len() == 2 && s.len() == 2 => (
                h.parse::<u32>().map_err(|_| format!("invalid date `{input}`"))?,
                m.parse::<u32>().map_err(|_| format!("invalid date `{input}`"))?,
                s.parse::<u32>().map_err(|_| format!("invalid date `{input}`"))?,
                DatePrecision::DateHourMinuteSecond,
            ),
            _ => return Err(format!("invalid date `{input}`")),
        };
        validate_date_parts(year, month, day, hour, minute, second, input)?;
        Ok(Self { year, month, day, hour, minute, second, precision, timezone })
    }

    pub fn to_iso8601(&self) -> String {
        let mut out = match self.precision {
            DatePrecision::Year => format!("{:04}", self.year),
            DatePrecision::YearMonth => format!("{:04}-{:02}", self.year, self.month),
            DatePrecision::Date => format!("{:04}-{:02}-{:02}", self.year, self.month, self.day),
            DatePrecision::DateHour => format!("{:04}-{:02}-{:02}T{:02}:00", self.year, self.month, self.day, self.hour),
            DatePrecision::DateHourMinute => {
                format!("{:04}-{:02}-{:02}T{:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute)
            }
            DatePrecision::DateHourMinuteSecond => {
                format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)
            }
        };
        if matches!(self.precision, DatePrecision::DateHour | DatePrecision::DateHourMinute | DatePrecision::DateHourMinuteSecond) {
            match self.timezone {
                DateTimezone::None => {}
                DateTimezone::Utc => out.push('Z'),
                DateTimezone::Offset(secs) => {
                    let sign = if secs >= 0 { '+' } else { '-' };
                    let abs = secs.unsigned_abs();
                    out.push_str(&format!("{sign}{:02}:{:02}", abs / 3600, (abs % 3600) / 60));
                }
            }
        }
        out
    }

    pub fn to_pdf_string(&self) -> String {
        let mut out = match self.precision {
            DatePrecision::Year => format!("D:{:04}", self.year),
            DatePrecision::YearMonth => format!("D:{:04}{:02}", self.year, self.month),
            DatePrecision::Date => format!("D:{:04}{:02}{:02}", self.year, self.month, self.day),
            DatePrecision::DateHour => format!("D:{:04}{:02}{:02}{:02}", self.year, self.month, self.day, self.hour),
            DatePrecision::DateHourMinute => {
                format!("D:{:04}{:02}{:02}{:02}{:02}", self.year, self.month, self.day, self.hour, self.minute)
            }
            DatePrecision::DateHourMinuteSecond => {
                format!("D:{:04}{:02}{:02}{:02}{:02}{:02}", self.year, self.month, self.day, self.hour, self.minute, self.second)
            }
        };
        match self.timezone {
            DateTimezone::None => {}
            DateTimezone::Utc => out.push('Z'),
            DateTimezone::Offset(secs) => {
                let sign = if secs >= 0 { '+' } else { '-' };
                let abs = secs.unsigned_abs();
                out.push_str(&format!("{sign}{:02}'{:02}'", abs / 3600, (abs % 3600) / 60));
            }
        }
        out
    }
}

fn validate_date_parts(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32, input: &str) -> Result<(), String> {
    if !(0..=9999).contains(&year) {
        return Err(format!("invalid year in date `{input}`"));
    }
    if NaiveDate::from_ymd_opt(year, month, day).is_none() {
        return Err(format!("invalid calendar date `{input}`"));
    }
    if NaiveTime::from_hms_opt(hour, minute, second).is_none() {
        return Err(format!("invalid time in date `{input}`"));
    }
    Ok(())
}

fn parse_pdf_tz(tz: &str, input: &str) -> Result<DateTimezone, String> {
    if tz.is_empty() {
        return Ok(DateTimezone::None);
    }
    if tz == "Z" || tz == "z" || tz == "Z00'00'" {
        return Ok(DateTimezone::Utc);
    }
    let bytes = tz.as_bytes();
    let sign = match bytes.first() {
        Some(b'+') => 1,
        Some(b'-') => -1,
        _ => return Err(format!("invalid timezone in date `{input}`")),
    };
    let rest = &tz[1..];
    let (h, m) = if let Some((hs, ms)) = rest.split_once('\'') {
        let ms = ms.trim_end_matches('\'');
        let h: i32 = hs.parse().map_err(|_| format!("invalid timezone in date `{input}`"))?;
        let m: i32 = if ms.is_empty() { 0 } else { ms.parse().map_err(|_| format!("invalid timezone in date `{input}`"))? };
        (h, m)
    } else {
        let h: i32 = rest.parse().map_err(|_| format!("invalid timezone in date `{input}`"))?;
        (h, 0)
    };
    if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
        return Err(format!("invalid timezone in date `{input}`"));
    }
    Ok(DateTimezone::Offset(sign * (h * 3600 + m * 60)))
}

fn split_iso_tz<'a>(s: &'a str, input: &str) -> Result<(&'a str, DateTimezone), String> {
    if let Some(time) = s.strip_suffix('Z').or_else(|| s.strip_suffix('z')) {
        return Ok((time, DateTimezone::Utc));
    }
    if let Some(pos) = s.rfind(['+', '-']) {
        let time = &s[..pos];
        let sign = if s.as_bytes()[pos] == b'+' { 1 } else { -1 };
        let tz = &s[pos + 1..];
        let (h, m) = if let Some((hs, ms)) = tz.split_once(':') {
            (
                hs.parse::<i32>().map_err(|_| format!("invalid timezone in date `{input}`"))?,
                ms.parse::<i32>().map_err(|_| format!("invalid timezone in date `{input}`"))?,
            )
        } else if tz.len() == 4 {
            (
                tz[0..2].parse::<i32>().map_err(|_| format!("invalid timezone in date `{input}`"))?,
                tz[2..4].parse::<i32>().map_err(|_| format!("invalid timezone in date `{input}`"))?,
            )
        } else {
            return Err(format!("invalid timezone in date `{input}`"));
        };
        if !(0..=23).contains(&h) || !(0..=59).contains(&m) {
            return Err(format!("invalid timezone in date `{input}`"));
        }
        return Ok((time, DateTimezone::Offset(sign * (h * 3600 + m * 60))));
    }
    Ok((s, DateTimezone::None))
}

pub fn now_iso_utc() -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now().duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
        let (year, date) = crate::time::utc_parts(secs, 0);
        Some(format!("{year:04}-{}", date.format("%m-%dT%H:%M:%SZ")))
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

pub fn parse_keywords(text: &str) -> Vec<String> {
    clean_keywords(text.split([';', ',']))
}

pub fn parse_semicolon_list(text: &str) -> Vec<String> {
    clean_keywords(text.split(';'))
}

pub fn parse_keywords_keeping(text: &str, kept: &[String]) -> Vec<String> {
    let mut whole: Vec<&str> = kept.iter().map(|k| k.trim()).filter(|k| k.contains([';', ','])).collect();
    whole.sort_by_key(|k| std::cmp::Reverse(k.len()));
    let separator = |c: char| c == ';' || c == ',';
    let mut words = Vec::new();
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches(|c: char| separator(c) || c.is_whitespace());
        if rest.is_empty() {
            break;
        }
        let kept_here = whole.iter().find(|k| rest.strip_prefix(**k).is_some_and(|after| after.trim_start().chars().next().is_none_or(separator)));
        let end = kept_here.map_or_else(|| rest.find(separator).unwrap_or(rest.len()), |k| k.len());
        let (word, after) = rest.split_at_checked(end).unwrap_or((rest, ""));
        words.push(word);
        rest = after;
    }
    clean_keywords(words)
}

pub fn clean_keywords<'a>(words: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    words.into_iter().map(str::trim).filter(|w| !w.is_empty() && seen.insert(*w)).map(str::to_string).collect()
}

impl Document {
    pub fn metadata_title(&self) -> &str {
        let t = self.file_info.document_title.trim();
        if t.is_empty() { &self.title } else { t }
    }

    pub fn metadata_author(&self) -> Option<&str> {
        let a = self.file_info.author.trim();
        (!a.is_empty()).then_some(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::build::NewDocument;

    #[test]
    fn keywords_split_at_semicolons_and_commas() {
        assert_eq!(parse_keywords(" spring; catalog,  shoes ;;spring , "), ["spring", "catalog", "shoes"]);
        assert!(parse_keywords(" ; , ").is_empty());
    }

    #[test]
    fn keywords_with_separators_stay_whole_when_another_one_changes() {
        let kept = ["Washington, DC".to_string(), "map".into(), "a; b".into()];
        assert_eq!(parse_keywords_keeping("Washington, DC; atlas", &kept), ["Washington, DC", "atlas"]);
        assert_eq!(parse_keywords_keeping("atlas, a; b ;Washington, DC", &kept), ["atlas", "a; b", "Washington, DC"]);
        assert_eq!(parse_keywords_keeping("Washington, D.C.; map", &kept), ["Washington", "D.C.", "map"]);
        assert_eq!(parse_keywords_keeping("Washington, DCX", &kept), ["Washington", "DCX"]);
        assert_eq!(parse_keywords_keeping(" spring; catalog,  shoes ;;spring , ", &[]), ["spring", "catalog", "shoes"]);
    }

    #[test]
    fn the_metadata_title_falls_back_to_the_document_name() {
        let mut d = Document::new(&NewDocument { title: "Flyer".into(), ..Default::default() });
        assert_eq!((d.metadata_title(), d.metadata_author()), ("Flyer", None));
        d.file_info.document_title = "  Spring Catalog ".into();
        d.file_info.author = " Ana ".into();
        assert_eq!((d.metadata_title(), d.metadata_author()), ("Spring Catalog", Some("Ana")));
        d.file_info.document_title = "   ".into();
        assert_eq!(d.metadata_title(), "Flyer");
    }

    #[test]
    fn a_document_without_file_info_saves_as_before() {
        let mut d = Document::new(&NewDocument::default());
        let v = serde_json::to_value(&d).unwrap();
        assert!(v.get("fileInfo").is_none());
        d.file_info.keywords = vec!["a".into()];
        d.file_info.copyright_notice = "© 2026 Ana".into();
        let json = serde_json::to_string(&d).unwrap();
        let back: Document = serde_json::from_str(&json).unwrap();
        assert_eq!(back.file_info, d.file_info);
    }

    #[test]
    fn metadata_date_parses_iso_and_pdf_dates() {
        let iso = MetadataDate::parse("2025-05-01T12:30:45Z").unwrap();
        assert_eq!(iso.to_iso8601(), "2025-05-01T12:30:45Z");
        assert_eq!(iso.to_pdf_string(), "D:20250501123045Z");

        let pdf = MetadataDate::parse("D:20250501123045-05'00'").unwrap();
        assert_eq!(pdf.to_iso8601(), "2025-05-01T12:30:45-05:00");
        assert_eq!(pdf.to_pdf_string(), "D:20250501123045-05'00'");

        let date_only = MetadataDate::parse("2025-03-15").unwrap();
        assert_eq!(date_only.to_iso8601(), "2025-03-15");
        assert_eq!(date_only.to_pdf_string(), "D:20250315");

        assert!(MetadataDate::parse("2025-02-30").is_err());
        assert!(MetadataDate::parse("not-a-date").is_err());
    }

    #[test]
    fn pdfx_key_escaping_and_doi_normalization() {
        assert_eq!(escape_pdfx_key("Project Code"), "Project\u{2182}0020Code");
        assert_eq!(escape_pdfx_key("SimpleKey"), "SimpleKey");
        assert_eq!(normalize_doi("https://doi.org/10.1234/abc"), "10.1234/abc");
        assert_eq!(normalize_doi("doi:10.1234/abc"), "10.1234/abc");
        assert!(validate_custom_info_key("Title").is_err());
        assert!(validate_custom_info_key("Project Code").is_ok());
        assert!(validate_custom_namespace("dc", "http://example.com").is_err());
        assert!(validate_custom_namespace("acme", "https://ns.acme.example/1.0/").is_ok());
    }
}
