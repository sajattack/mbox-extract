use mbox_reader::{MboxFile, MboxReader, Entry};
use mail_parser::{MessageParser, DateTime, MimeHeaders};
use sanitize_filename::sanitize;
use env_logger;
use log::{info, debug};
use jiff::Timestamp;

use std::{fs, io::Write, path::{Path, PathBuf}, str::FromStr, time::SystemTime};

use clap::Parser;

#[derive(Debug, Clone, clap::ValueEnum)]
enum Format
{
    Text,
    Html,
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
struct Args {
    mbox_path: String,
    output_dir: String,
    format: Format,
}

fn main() -> Result<(), anyhow::Error> {
    env_logger::init();
    let args = Args::parse();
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
        let date_str = date.to_rfc3339();
        let sender = parsed.from().unwrap().as_list().unwrap().first().unwrap();
        let _sender_name = sender.name().unwrap_or("");
        let sender_address = sender.address().unwrap_or("");
        let subject = parsed.subject().unwrap_or("");

        info!("Message {:09}/{:09}", pos+1, total);

        let mut path = PathBuf::new();
        path.push(&args.output_dir);
        path.push("Inbox");
        path.push(date.year.to_string());
        fs::create_dir_all(&path)?;
        let mut file_path = path.clone();
        let filename = format!("{date_str}-{sender_address}-{subject}.txt");
        let safe_filename = sanitize(filename);
        file_path.push(safe_filename.clone());

        let file_path_str = file_path.to_str().unwrap();
        debug!("{file_path_str}");

        let mut file = fs::File::create(file_path)?;
        match args.format {
            Format::Text => file.write_all(text.as_bytes())?,
            Format::Html => file.write_all(html.as_bytes())?,
            Format::Raw => file.write_all(raw)?,
        }
        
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
