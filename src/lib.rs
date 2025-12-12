use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

pub fn get_input(year: u16, day: u8) -> Result<String> {
    let file_path = format!("inputs/{}/day{:02}.txt", year, day);
    let path = Path::new(&file_path);

    if path.exists() {
        return Ok(fs::read_to_string(path)?.trim_end().to_string());
    }

    dotenvy::dotenv().ok();
    let session = std::env::var("AOC_SESSION").context("AOC_SESSION not found")?;

    println!("Downloading input for Year {} Day {}...", year, day);
    let client = reqwest::blocking::Client::new();
    let response = client
        .get(format!(
            "https://adventofcode.com/{}/day/{}/input",
            year, day
        ))
        .header("Cookie", format!("session={}", session))
        .header("User-Agent", "Hellow :3")
        .send()
        .context("Request failed")?;

    if !response.status().is_success() {
        anyhow::bail!("Server error: {}", response.status());
    }

    let input = response.text()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, &input)?;

    Ok(input.trim_end().to_string())
}

