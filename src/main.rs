// Rust Acronym Management Tool (RAMT)
//
// Copyright 2023-2026 Simon Rowe (simon@wiremoons.com).
// https://github.com/wiremoons/ramt
//
// File: main.rs

mod dbmanage;
mod version;

fn main() {
    version::show();
    dbmanage::rundb().unwrap();
}
