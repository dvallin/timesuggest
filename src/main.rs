use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};

fn stream_reflog() -> Result<(), Box<dyn std::error::Error>> {
    let mut child = Command::new("git")
        .args(["log", "-g", "--date=iso-strict", "--pretty=format:%cd|%gs"])
        .stdout(Stdio::piped())
        .spawn()?;

    let stdout = child.stdout.take().unwrap();
    let reader = BufReader::new(stdout);

    for line in reader.lines() {
        let line = line?;
        println!("{}", line);
    }

    Ok(())
}

fn main() {
    let _ = stream_reflog();
}
