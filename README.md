# timesuggest

A simple Rust-based CLI tool that helps you suggest Jira issues for time booking by scanning your local Git reflog.

## Overview

`timesuggest` parses your Git reflog to find patterns matching Jira issue keys (e.g., `RISE-123`). It looks through both branch names (from checkouts) and commit messages, grouping them by day. This is particularly useful for end-of-day or end-of-week time tracking when you need to remember which tasks you worked on.

## Features

- **Streamed Parsing**: Efficiently streams and parses Git output.
- **Configurable Project Prefix**: Look for any Jira project key (defaults to `RISE`).
- **Date Filtering**: Limit the history to a specific number of days (defaults to today only).
- **Deduplication**: Automatically handles multiple commits or checkouts for the same issue on the same day.

## Installation

To install `timesuggest` locally, ensure you have [Rust and Cargo](https://rustup.rs/) installed, then run:

```bash
# From the project root
cargo install --path .
```

This will install the `timesuggest` binary into your `~/.cargo/bin` directory.

## Usage

### Get today's work
By default, it shows unique Jira issues found in today's reflog for the project prefix `RISE`:
```bash
timesuggest
```

### Get the last 7 days
```bash
timesuggest --days 7
```

### Specify a different Jira project
```bash
timesuggest --project PROJECT_KEY
```

### Combined options
```bash
timesuggest -p JIRA -d 14
```

## How it works

The tool runs the following Git command under the hood:
`git log -g --date=iso-strict --pretty=format:%cd|%gs`

It then uses regular expressions to find issue keys in the output and groups them using a sorted map of dates to sets of issue strings.