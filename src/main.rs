use mbox_reader::MboxFile;
use mail_parser::{MessageParser, DateTime, MimeHeaders};
use sanitize_filename::sanitize;
use env_logger;
use log::{info, debug, warn};
use jiff::Timestamp;

use std::{fs, io::Write, path::{Path, PathBuf}, str::FromStr, time::SystemTime};

use clap::{Parser, crate_authors};

#[derive(Debug, Clone, clap::ValueEnum, Eq, PartialEq)]
enum Format
{
    /// Text body only
    Text,
    /// HTML body only
    Html,
    /// Entire message with all heaaders
    Raw,
}

enum Error {
    InvalidFormat,
}

impl FromStr for Format {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "text" => Ok(Format::Text),
            "html" => Ok(Format::Html),
            "raw" => Ok(Format::Raw),
            _ => Err(Error::InvalidFormat),
        }
    }
}

impl Into<&'static str> for Format {
    fn into(self) -> &'static str {
        match self {
            Format::Text => "text",
            Format::Html => "html",
            Format::Raw => "raw",
        }
    }
}

#[derive(Parser, Debug)]
#[command(author=crate_authors!("\n"), version, about, help_template = "\
{before-help}{name} {version}
Created by:\n{author-with-newline}
{about-with-newline}
{usage-heading} {usage}

{all-args}{after-help}
")]
/// Extracts a mailbox text format file to individual text files per-message, with attachments
struct Args {
    /// Path to mailbox text format input file
    mbox_path: String,
    /// Path to output directory
    output_dir: String,
    /// Output format
    format: Format,
}

fn main() -> Result<(), anyhow::Error> {
    env_logger::init();

    let args = Args::parse();
    info!("Parsing mbox file: {0}", args.mbox_path);
    let mbox_file = MboxFile::from_file(Path::new(&args.mbox_path))?;
    let total = mbox_file.iter().count();
    for (pos, entry) in mbox_file.iter().enumerate() {
        let message_data = entry.message().unwrap();
        let parser = MessageParser::new();
        let parsed = parser.parse(message_data).unwrap();
        let text = parsed.body_text(0).unwrap_or(std::borrow::Cow::Borrowed(""));
        let raw = parsed.raw_message();
        let html = parsed.body_html(0).unwrap_or(std::borrow::Cow::Borrowed(""));
        let date_default = DateTime::default();
        let date = parsed.date().unwrap_or(&date_default);
        if date.eq(&date_default) { warn!("No date parsed for message {pos}"); }
        let date_str = date.to_rfc3339();
        let sender = parsed.from().unwrap().as_list().unwrap().first().unwrap();
        let _sender_name = sender.name().unwrap_or("");
        let sender_address = sender.address().unwrap_or("");
        if sender_address.is_empty() { warn!("No sender parsed for message {pos}"); }
        let subject = parsed.subject().unwrap_or("");
        if subject.is_empty() { warn!("No subject parsed for message {pos}"); }

        info!("Message {:09}/{:09}", pos+1, total);

        let mut path = PathBuf::new();
        path.push(&args.output_dir);
        path.push("Inbox");
        path.push(date.year.to_string());
        fs::create_dir_all(&path)?;
        let mut file_path = path.clone();
        let extension = if args.format == Format::Html { ".html" } else { ".txt" };
        let filename = format!("{date_str}-{sender_address}-{subject}{extension}");
        let safe_filename = sanitize(filename);
        file_path.push(safe_filename.clone());

        let file_path_str = file_path.to_str().unwrap();
        debug!("{file_path_str}");

        let mut file = fs::File::create(file_path)?;
        let body = match args.format {
            Format::Text => text.as_bytes(),
            Format::Html => html.as_bytes(),
            Format::Raw => raw,
        };
        if body.is_empty() { warn!("No body parsed for message {pos}"); }
        file.write_all(body)?;
        
        let ts: Timestamp = date.to_rfc3339().parse().unwrap_or_default();
        file.set_modified(SystemTime::from(ts))?;

        for (pos, attachment) in parsed.attachments().enumerate() {
            let mut path = PathBuf::new();
            path.push(&args.output_dir);
            path.push("Inbox");
            path.push(date.year.to_string());
            path.push("Attach");
            fs::create_dir_all(&path)?;
            let pos_str = pos.to_string();
            let attachment_name = attachment.attachment_name().unwrap_or(&pos_str);
            if attachment_name == pos_str { warn!("No filename found for attachment {pos}") };
            let filename = format!("{date_str}-{sender_address}-{attachment_name}");
            path.push(sanitize(filename));

            let file_path_str = path.to_str().unwrap();
            debug!("{file_path_str}");

            let mut attachment_file = fs::File::create(path)?;
            attachment_file.write_all(attachment.contents())?;

            let ts: Timestamp = date.to_rfc3339().parse().unwrap_or_default();
            attachment_file.set_modified(SystemTime::from(ts))?;
        }
    }
    Ok(())
}
