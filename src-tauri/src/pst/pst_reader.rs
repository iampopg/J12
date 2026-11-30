//! Pure-Rust Microsoft Outlook `.pst` and `.ost` parser (Unicode & ANSI NDB/LTP stores).

use std::collections::HashSet;
use std::path::Path;
use std::rc::Rc;

use outlook_pst::{
    ltp::prop_context::PropertyValue,
    messaging::{
        attachment::{AnsiAttachment, UnicodeAttachment},
        message::{AnsiMessage, Message, UnicodeMessage},
        store::{AnsiStore, EntryId, Store, UnicodeStore},
    },
    ndb::node_id::NodeId,
    AnsiPstFile, UnicodePstFile,
};

use super::classify_folder;
use super::pst_props::*;
use crate::db::generate_id;
use crate::parser::types::{RawAttachment, RawEmail};

fn build_raw_email_from_message(
    msg: &dyn Message,
    attachments: Vec<RawAttachment>,
    folder_path: &str,
) -> Option<RawEmail> {
    let props = msg.properties();
    if let Ok(msg_class) = props.message_class() {
        let lower_cls = msg_class.to_lowercase();
        if (lower_cls.starts_with("ipm.configuration") || lower_cls.starts_with("ipm.microsoft."))
            && get_msg_str(props, &[PID_SUBJECT]).is_none()
        {
            return None;
        }
    }

    let transport_headers = get_msg_str(props, &[PID_TRANSPORT_HEADERS]).unwrap_or_default();
    let parsed_hdr = if !transport_headers.is_empty() {
        crate::parser::eml::parse_rfc5322(&format!("{}\r\n\r\n", transport_headers), 0, 0).ok()
    } else {
        None
    };

    let from_addr = get_msg_str(
        props,
        &[PID_SENDER_SMTP, PID_SENT_REPR_SMTP, PID_SENDER_EMAIL, PID_SENT_REPR_EMAIL],
    )
    .filter(|a| a.contains('@'))
    .or_else(|| parsed_hdr.as_ref().map(|h| h.from_addr.clone()).filter(|a| !a.is_empty()))
    .or_else(|| get_msg_str(props, &[PID_SENDER_EMAIL, PID_SENT_REPR_EMAIL, PID_SENDER_NAME]))
    .unwrap_or_else(|| "unknown@pst.local".to_string());

    let from_display = get_msg_str(props, &[PID_SENDER_NAME, PID_SENT_REPR_NAME])
        .or_else(|| parsed_hdr.as_ref().and_then(|h| h.from_display.clone()));

    let (mut to_addrs, to_display_names, mut cc_addrs, cc_display_names, mut bcc_addrs) =
        extract_recipients(msg.recipient_table());

    if to_addrs.is_empty() {
        to_addrs = split_display_addrs(get_msg_str(props, &[PID_DISPLAY_TO]));
    }
    if cc_addrs.is_empty() {
        cc_addrs = split_display_addrs(get_msg_str(props, &[PID_DISPLAY_CC]));
    }
    if bcc_addrs.is_empty() {
        bcc_addrs = split_display_addrs(get_msg_str(props, &[PID_DISPLAY_BCC]));
    }

    let subject = get_msg_str(props, &[PID_SUBJECT]);
    let message_id = get_msg_str(props, &[PID_INTERNET_MSG_ID])
        .map(|s| s.trim_matches(|c| c == '<' || c == '>' || c == ' ').to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| format!("pst_{}", generate_id()));

    let date_sent = get_msg_time(
        props,
        &[PID_CLIENT_SUBMIT_TIME, PID_DELIVERY_TIME, PID_CREATION_TIME],
    )
    .or_else(|| parsed_hdr.as_ref().and_then(|h| h.date_sent));

    let body_text = get_msg_str(props, &[PID_BODY]);
    let body_html = get_msg_str(props, &[PID_BODY_HTML]);

    let raw_size = props
        .get(PID_MESSAGE_SIZE)
        .and_then(|v| match v {
            PropertyValue::Integer32(n) if *n > 0 => Some(*n as u64),
            _ => None,
        })
        .unwrap_or_else(|| {
            (body_text.as_ref().map(|s| s.len()).unwrap_or(0)
                + body_html.as_ref().map(|s| s.len()).unwrap_or(0)) as u64
        });

    let (folder_category, recovery_status) = classify_folder(folder_path);
    let headers_raw = if !transport_headers.is_empty() {
        transport_headers
    } else {
        format!(
            "Message-ID: <{}>\r\nFrom: {}\r\nTo: {}\r\nSubject: {}\r\nX-PST-Folder: {}\r\n",
            message_id,
            from_addr,
            to_addrs.join(", "),
            subject.as_deref().unwrap_or(""),
            folder_path
        )
    };

    let importance = match props.get(PID_IMPORTANCE) {
        Some(PropertyValue::Integer32(2)) => Some("High".to_string()),
        Some(PropertyValue::Integer32(0)) => Some("Low".to_string()),
        _ => None,
    };

    let references = get_msg_str(props, &[PID_INTERNET_REFS])
        .map(|r| {
            r.split_whitespace()
                .map(|t| t.trim_matches(|c| c == '<' || c == '>').to_string())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();

    Some(RawEmail {
        message_id,
        from_addr,
        from_display,
        to_addrs,
        to_display_names,
        cc_addrs,
        cc_display_names,
        bcc_addrs,
        subject: subject.clone(),
        subject_raw: subject,
        date_sent,
        headers_raw,
        headers_json: parsed_hdr
            .as_ref()
            .map(|h| h.headers_json.clone())
            .unwrap_or_else(|| "{}".to_string()),
        body_text,
        body_html,
        raw_size,
        raw_offset: 0,
        folder_name: Some(folder_path.to_string()),
        folder_category,
        recovery_status,
        attachments,
        warnings: Vec::new(),
        received_chain: parsed_hdr
            .as_ref()
            .map(|h| h.received_chain.clone())
            .unwrap_or_default(),
        return_path: parsed_hdr.as_ref().and_then(|h| h.return_path.clone()),
        reply_to: parsed_hdr.as_ref().and_then(|h| h.reply_to.clone()),
        x_mailer: parsed_hdr.as_ref().and_then(|h| h.x_mailer.clone()),
        x_originating_ip: parsed_hdr.as_ref().and_then(|h| h.x_originating_ip.clone()),
        importance,
        in_reply_to: get_msg_str(props, &[PID_IN_REPLY_TO]),
        references,
        x_to_header: None,
        x_cc_header: None,
    })
}

enum OpenedPst {
    Unicode(Rc<UnicodeStore>),
    Ansi(Rc<AnsiStore>),
}

impl OpenedPst {
    fn as_store(&self) -> Rc<dyn Store> {
        match self {
            Self::Unicode(s) => s.clone(),
            Self::Ansi(s) => s.clone(),
        }
    }

    fn read_message_with_attachments(
        &self,
        entry_id: &EntryId,
        folder_path: &str,
    ) -> Option<RawEmail> {
        match self {
            Self::Unicode(store) => {
                let msg = UnicodeMessage::read(store.clone(), entry_id, None).ok()?;
                let mut atts = Vec::new();
                if let Some(att_tc) = msg.attachment_table() {
                    for row in att_tc.rows_matrix() {
                        let sub_nid = NodeId::from(u32::from(row.id()));
                        if let Ok(att) = UnicodeAttachment::read(msg.clone(), sub_nid, None) {
                            if let Some(raw_att) = convert_attachment_obj(att.as_ref()) {
                                atts.push(raw_att);
                            }
                        }
                    }
                }
                build_raw_email_from_message(msg.as_ref(), atts, folder_path)
            }
            Self::Ansi(store) => {
                let msg = AnsiMessage::read(store.clone(), entry_id, None).ok()?;
                let mut atts = Vec::new();
                if let Some(att_tc) = msg.attachment_table() {
                    for row in att_tc.rows_matrix() {
                        let sub_nid = NodeId::from(u32::from(row.id()));
                        if let Ok(att) = AnsiAttachment::read(msg.clone(), sub_nid, None) {
                            if let Some(raw_att) = convert_attachment_obj(att.as_ref()) {
                                atts.push(raw_att);
                            }
                        }
                    }
                }
                build_raw_email_from_message(msg.as_ref(), atts, folder_path)
            }
        }
    }
}

fn walk_folder_tree(
    pst: &OpenedPst,
    store: &Rc<dyn Store>,
    entry_id: &EntryId,
    parent_path: &str,
    visited_folders: &mut HashSet<u32>,
    out_emails: &mut Vec<RawEmail>,
) {
    let raw_nid = u32::from(entry_id.node_id());
    if !visited_folders.insert(raw_nid) {
        return;
    }

    let Ok(folder) = store.open_folder(entry_id) else {
        return;
    };

    let folder_name = folder
        .properties()
        .display_name()
        .unwrap_or_default()
        .trim()
        .to_string();

    let current_path = match (parent_path.is_empty(), folder_name.is_empty()) {
        (true, true) => "Root".to_string(),
        (true, false) => folder_name,
        (false, true) => parent_path.to_string(),
        (false, false) => format!("{}/{}", parent_path, folder_name),
    };

    if let Some(contents) = folder.contents_table() {
        for row in contents.rows_matrix() {
            let msg_nid = NodeId::from(u32::from(row.id()));
            if let Ok(msg_entry_id) = store.properties().make_entry_id(msg_nid) {
                if let Some(raw_email) =
                    pst.read_message_with_attachments(&msg_entry_id, &current_path)
                {
                    out_emails.push(raw_email);
                }
            }
        }
    }

    if let Some(hierarchy) = folder.hierarchy_table() {
        for row in hierarchy.rows_matrix() {
            let child_nid = NodeId::from(u32::from(row.id()));
            if let Ok(child_entry_id) = store.properties().make_entry_id(child_nid) {
                walk_folder_tree(
                    pst,
                    store,
                    &child_entry_id,
                    &current_path,
                    visited_folders,
                    out_emails,
                );
            }
        }
    }
}

/// Parse an Outlook `.pst` or `.ost` file (Unicode or ANSI) and extract all messages & attachments.
pub fn parse_pst_or_ost(path: &Path) -> Result<Vec<RawEmail>, String> {
    let opened = match UnicodePstFile::open(path) {
        Ok(pst_file) => {
            let store = UnicodeStore::read(Rc::new(pst_file))
                .map_err(|e| format!("Failed to read Unicode PST/OST store: {}", e))?;
            OpenedPst::Unicode(store)
        }
        Err(_) => {
            let pst_file = AnsiPstFile::open(path)
                .map_err(|e| format!("Invalid or unsupported PST/OST file: {}", e))?;
            let store = AnsiStore::read(Rc::new(pst_file))
                .map_err(|e| format!("Failed to read ANSI PST store: {}", e))?;
            OpenedPst::Ansi(store)
        }
    };

    let store = opened.as_store();
    let mut visited_folders = HashSet::new();
    let mut emails = Vec::new();

    if let Ok(ipm_root) = store.properties().ipm_sub_tree_entry_id() {
        walk_folder_tree(&opened, &store, &ipm_root, "", &mut visited_folders, &mut emails);
    }

    if let Ok(wastebasket) = store.properties().ipm_wastebasket_entry_id() {
        walk_folder_tree(
            &opened,
            &store,
            &wastebasket,
            "Deleted Items",
            &mut visited_folders,
            &mut emails,
        );
    }

    if let Ok(root_hier) = store.root_hierarchy_table() {
        for row in root_hier.rows_matrix() {
            let child_nid = NodeId::from(u32::from(row.id()));
            if let Ok(child_entry_id) = store.properties().make_entry_id(child_nid) {
                walk_folder_tree(
                    &opened,
                    &store,
                    &child_entry_id,
                    "",
                    &mut visited_folders,
                    &mut emails,
                );
            }
        }
    }

    Ok(emails)
}
