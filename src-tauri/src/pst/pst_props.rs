//! MAPI property constants and helper extractors for Outlook PST/OST archives.

use std::rc::Rc;
use chrono::{DateTime, TimeZone, Utc};
use outlook_pst::{
    ltp::{prop_context::PropertyValue, table_context::TableContext},
    messaging::{
        attachment::{Attachment, AttachmentData},
        message::MessageProperties,
    },
};

use crate::parser::types::RawAttachment;

pub const PID_IMPORTANCE: u16 = 0x0017;
pub const PID_SUBJECT: u16 = 0x0037;
pub const PID_CLIENT_SUBMIT_TIME: u16 = 0x0039;
pub const PID_SENT_REPR_NAME: u16 = 0x0041;
pub const PID_SENT_REPR_EMAIL: u16 = 0x0042;
pub const PID_TRANSPORT_HEADERS: u16 = 0x007D;
pub const PID_SENDER_NAME: u16 = 0x0C1A;
pub const PID_SENDER_EMAIL: u16 = 0x0C1F;
pub const PID_RECIPIENT_TYPE: u16 = 0x0C15;
pub const PID_DISPLAY_BCC: u16 = 0x0E02;
pub const PID_DISPLAY_CC: u16 = 0x0E03;
pub const PID_DISPLAY_TO: u16 = 0x0E04;
pub const PID_DELIVERY_TIME: u16 = 0x0E06;
pub const PID_MESSAGE_SIZE: u16 = 0x0E08;
pub const PID_BODY: u16 = 0x1000;
pub const PID_BODY_HTML: u16 = 0x1013;
pub const PID_INTERNET_MSG_ID: u16 = 0x1035;
pub const PID_INTERNET_REFS: u16 = 0x1039;
pub const PID_IN_REPLY_TO: u16 = 0x1042;
pub const PID_DISPLAY_NAME: u16 = 0x3001;
pub const PID_EMAIL_ADDRESS: u16 = 0x3003;
pub const PID_CREATION_TIME: u16 = 0x3007;
pub const PID_ATTACH_FILENAME: u16 = 0x3704;
pub const PID_ATTACH_LONG_FILENAME: u16 = 0x3707;
pub const PID_ATTACH_MIME_TAG: u16 = 0x370E;
pub const PID_ATTACH_CONTENT_ID: u16 = 0x3712;
pub const PID_SMTP_ADDRESS: u16 = 0x39FE;
pub const PID_SENDER_SMTP: u16 = 0x5D01;
pub const PID_SENT_REPR_SMTP: u16 = 0x5D02;

pub fn prop_to_string(val: &PropertyValue) -> Option<String> {
    match val {
        PropertyValue::Unicode(s) => {
            let t = s.to_string().trim_matches('\0').trim().to_string();
            (!t.is_empty()).then_some(t)
        }
        PropertyValue::String8(s) => {
            let t = s.to_string().trim_matches('\0').trim().to_string();
            (!t.is_empty()).then_some(t)
        }
        PropertyValue::Binary(b) => {
            let s = String::from_utf8_lossy(b.buffer()).trim_matches('\0').trim().to_string();
            (!s.is_empty()).then_some(s)
        }
        _ => None,
    }
}

pub fn filetime_to_utc(ticks: i64) -> Option<DateTime<Utc>> {
    const EPOCH_DIFF_SECS: i64 = 11_644_473_600;
    if ticks <= 0 {
        return None;
    }
    let total_secs = ticks / 10_000_000;
    let unix_secs = total_secs.checked_sub(EPOCH_DIFF_SECS)?;
    let nanos = ((ticks % 10_000_000) * 100) as u32;
    Utc.timestamp_opt(unix_secs, nanos).single()
}

pub fn get_msg_str(props: &MessageProperties, ids: &[u16]) -> Option<String> {
    for &id in ids {
        if let Some(v) = props.get(id).and_then(prop_to_string) {
            return Some(v);
        }
    }
    None
}

pub fn get_msg_time(props: &MessageProperties, ids: &[u16]) -> Option<DateTime<Utc>> {
    for &id in ids {
        if let Some(PropertyValue::Time(ticks)) = props.get(id) {
            if let Some(dt) = filetime_to_utc(*ticks) {
                return Some(dt);
            }
        }
    }
    None
}

pub fn split_display_addrs(s: Option<String>) -> Vec<String> {
    s.unwrap_or_default()
        .split([';', ','])
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

pub fn extract_recipients(
    table: Option<&Rc<dyn TableContext>>,
) -> (Vec<String>, Vec<String>, Vec<String>, Vec<String>, Vec<String>) {
    let mut to_addrs = Vec::new();
    let mut to_names = Vec::new();
    let mut cc_addrs = Vec::new();
    let mut cc_names = Vec::new();
    let mut bcc_addrs = Vec::new();

    let Some(tc) = table else {
        return (to_addrs, to_names, cc_addrs, cc_names, bcc_addrs);
    };

    let ctx = tc.context();
    let cols = ctx.columns();
    for row in tc.rows_matrix() {
        let Ok(values) = row.columns(ctx) else { continue };
        let mut rtype = 1i32;
        let mut smtp: Option<String> = None;
        let mut email: Option<String> = None;
        let mut name: Option<String> = None;

        for (col_desc, col_val_opt) in cols.iter().zip(values.iter()) {
            let Some(col_val) = col_val_opt else { continue };
            let Ok(pval) = tc.read_column(col_val, col_desc.prop_type()) else { continue };
            match col_desc.prop_id() {
                PID_RECIPIENT_TYPE => {
                    if let PropertyValue::Integer32(v) = pval {
                        rtype = v;
                    }
                }
                PID_SMTP_ADDRESS => smtp = prop_to_string(&pval),
                PID_EMAIL_ADDRESS => email = prop_to_string(&pval),
                PID_DISPLAY_NAME => name = prop_to_string(&pval),
                _ => {}
            }
        }

        let resolved_addr = smtp
            .or_else(|| email.as_ref().filter(|e| e.contains('@')).cloned())
            .or(email)
            .or_else(|| name.clone());

        if let Some(addr) = resolved_addr {
            match rtype {
                2 => {
                    cc_addrs.push(addr);
                    if let Some(n) = name {
                        cc_names.push(n);
                    }
                }
                3 => bcc_addrs.push(addr),
                _ => {
                    to_addrs.push(addr);
                    if let Some(n) = name {
                        to_names.push(n);
                    }
                }
            }
        }
    }

    (to_addrs, to_names, cc_addrs, cc_names, bcc_addrs)
}

pub fn convert_attachment_obj(att: &dyn Attachment) -> Option<RawAttachment> {
    let props = att.properties();
    let filename = props
        .get(PID_ATTACH_LONG_FILENAME)
        .and_then(prop_to_string)
        .or_else(|| props.get(PID_ATTACH_FILENAME).and_then(prop_to_string))
        .or_else(|| props.get(PID_DISPLAY_NAME).and_then(prop_to_string));

    let content_type = props
        .get(PID_ATTACH_MIME_TAG)
        .and_then(prop_to_string)
        .unwrap_or_else(|| "application/octet-stream".to_string());

    let is_inline = props.get(PID_ATTACH_CONTENT_ID).and_then(prop_to_string).is_some();

    let data = match att.data() {
        Some(AttachmentData::Binary(bin)) => bin.buffer().to_vec(),
        _ => Vec::new(),
    };

    if data.is_empty() && filename.is_none() {
        return None;
    }

    Some(RawAttachment {
        filename,
        content_type,
        data,
        is_inline,
    })
}
