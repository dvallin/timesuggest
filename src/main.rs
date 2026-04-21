use chrono::{DateTime, FixedOffset, Local, NaiveDate};
use clap::Parser;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader};
use std::process::{Child, Command, Stdio};

/// Command line arguments for the tool.
#[derive(Parser, Debug)]
#[command(
    author,
    version,
    about = "Suggests Jira issues for time booking based on git reflog"
)]
struct Args {
    /// The project prefix to look for (e.g., "RISE", "JIRA")
    #[arg(short, long, default_value = "RISE")]
    project: String,

    /// How many days of history to include
    #[arg(short, long, default_value_t = 1)]
    days: u32,
}

/// Represents a single entry from the git reflog.
#[derive(Debug)]
pub struct RefLogEntry {
    pub date: DateTime<FixedOffset>,
    pub message: String,
}

/// A stream that reads git reflog entries via a child process.
pub struct RefLogStream {
    _child: Child,
    reader: BufReader<std::process::ChildStdout>,
}

impl RefLogStream {
    /// Spawns a git process to stream the reflog with ISO dates and subjects.
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut child = Command::new("git")
            .args(["log", "-g", "--date=iso-strict", "--pretty=format:%gd|%gs"])
            .stdout(Stdio::piped())
            .spawn()?;

        let stdout = child.stdout.take().ok_or("Failed to capture stdout")?;

        Ok(Self {
            _child: child,
            reader: BufReader::new(stdout),
        })
    }
}

impl Iterator for RefLogStream {
    type Item = Result<RefLogEntry, Box<dyn std::error::Error>>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut line = String::new();
        match self.reader.read_line(&mut line) {
            Ok(0) => None, // EOF
            Ok(_) => {
                let line = line.trim_end();
                let Some((date_str, message)) = line.split_once('|') else {
                    return Some(Err("Failed to parse reflog line".into()));
                };

                // Strip HEAD@{...} wrapper from reflog date format
                let date_str = date_str
                    .strip_prefix("HEAD@{")
                    .and_then(|s| s.strip_suffix('}'))
                    .unwrap_or(date_str);

                let entry = DateTime::parse_from_rfc3339(date_str)
                    .map(|date| RefLogEntry {
                        date,
                        message: message.to_string(),
                    })
                    .map_err(|e| e.into());

                Some(entry)
            }
            Err(e) => Some(Err(e.into())),
        }
    }
}

/// Groups patterns matched by the regex in the reflog by their date.
pub fn get_daily_jira_issues(
    reflog: impl Iterator<Item = Result<RefLogEntry, Box<dyn std::error::Error>>>,
    pattern: &Regex,
) -> Result<BTreeMap<NaiveDate, BTreeSet<String>>, Box<dyn std::error::Error>> {
    let mut daily_groups: BTreeMap<NaiveDate, BTreeSet<String>> = BTreeMap::new();

    for entry in reflog {
        let entry = entry?;
        let date = entry.date.date_naive();

        for mat in pattern.find_iter(&entry.message) {
            daily_groups
                .entry(date)
                .or_default()
                .insert(mat.as_str().to_string());
        }
    }

    Ok(daily_groups)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    // Regex to find Jira-style issue keys (e.g., PROJECT-123)
    let pattern_str = format!(r"{}-\d+", regex::escape(&args.project));
    let jira_pattern = Regex::new(&pattern_str)?;

    let reflog = RefLogStream::new()?;
    let daily_groups = get_daily_jira_issues(reflog, &jira_pattern)?;

    let today = Local::now().date_naive();
    let oldest_date = today - chrono::Duration::days(args.days as i64 - 1);

    // Print results starting from the most recent date, limited by the --days flag
    for (date, issues) in daily_groups.iter().rev() {
        if *date < oldest_date {
            break;
        }

        let issues_str: Vec<_> = issues.iter().cloned().collect::<Vec<_>>();
        println!("{}: {}", date.format("%Y-%m-%d"), issues_str.join(", "));
    }

    Ok(())
}
