// Rust Acronym Management Tool (RAMT)
//
// Copyright 2023-2026 Simon Rowe (simon@wiremoons.com).
// https://github.com/wiremoons/ramt
//
// File: dbmanage.rs

// SQLite Querries:
//
// LAST ACRONYM:
//     select acronym from acronyms order by rowid desc limit 1;

// SQLIte Version:
//     select sqlite_version();

// RECORD COUNT:
//     select count(*) from acronyms;

// LAST 5 NEW RECORDS:
//     "select rowid,ifnull(Acronym,''),ifnull(Definition,''),ifnull(Source,''),ifnull(Description,''),ifnull(Changed,'') from ACRONYMS Order by rowid DESC LIMIT 5;",

// SEARCH:
//       "select rowid,ifnull(Acronym,''),ifnull(Definition,''),ifnull(Source,''),ifnull(Description,''),ifnull(Changed,'') from ACRONYMS where Acronym like ? collate nocase order by Source;",

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags, Result};
use std::env;
use std::path::PathBuf;

#[derive(Debug)]
struct Acronym {
    rowid: i64,
    acronym: String,
    definition: String,
    source: String,
    description: String,
    changed: String,
    key: String,
}

impl Acronym {
    fn print_acronym(&self) {
        println!(
            "
ID:          {}
ACRONYM:     '{}' is '{}'.
SOURCE:      {}
LAST UPDATE: {}
DESCRIPTION: {}",
            self.rowid,
            self.acronym,
            self.definition,
            self.source,
            output_date_stamp(self.changed.clone()),
            self.description
        );
    }
}

///////////////////////////////////////////////////////////////////////////////
//       PRIVATE FUNCTIONS
///////////////////////////////////////////////////////////////////////////////

fn output_date_stamp(epoch_str: String) -> String {
    let epoch_num = epoch_str.parse::<i64>();
    // TODO: change below to manage error better and return "UNKNOWN" instead on failure.
    let dt: DateTime<Utc> =
        DateTime::from_timestamp(epoch_num.expect("Failed to create timestamp"), 0).unwrap();
    dt.to_rfc2822()
}

///////////////////////////////////////////////////////////////////////////////
//       PUBLIC FUNCTIONS
///////////////////////////////////////////////////////////////////////////////

pub fn rundb() -> Result<()> {
	// TODO : manage failure of missing env variable below
    let db_file = PathBuf::from(env::var("ACRODB").unwrap());
    let conn = Connection::open_with_flags(
        db_file,
        OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_URI
            | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;

    // conn.execute(
    //     "CREATE TABLE person (
    //         id   INTEGER PRIMARY KEY,
    //         name TEXT NOT NULL,
    //         data BLOB
    //     )",
    //     (), // empty list of parameters.
    // )?;
    // let me = Person {
    //     id: 0,
    //     name: "Steven".to_string(),
    //     data: None,
    // };
    // conn.execute(
    //     "INSERT INTO person (name, data) VALUES (?1, ?2)",
    //     (&me.name, &me.data),
    // )?;

    let mut stmt = conn.prepare("select rowid,ifnull(Acronym,''),ifnull(Definition,''),ifnull(Source,''),ifnull(Description,''),ifnull(Changed,''),ifnull(Key,'')  from ACRONYMS Order by rowid DESC LIMIT 5;")?;
    let acronym_iter = stmt.query_map([], |row| {
        Ok(Acronym {
            rowid: row.get(0)?,
            acronym: row.get(1)?,
            definition: row.get(2)?,
            source: row.get(3)?,
            description: row.get(4)?,
            changed: row.get(5)?,
            key: row.get(6)?,
        })
    })?;

    println!("Most recent acronyms:");
    for acronym in acronym_iter {
        // println!("{:?}\n", acronym.unwrap());
        let extracted_acronym = acronym.unwrap();
        extracted_acronym.print_acronym();
    }
    Ok(())
}
