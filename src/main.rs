use chrono::Datelike;
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();
    let current_year = chrono::Local::now().year() as u16;

    if args.len() >= 2 && (args[1] == "setup" || (args.len() == 3 && args[2] == "setup")) {
        let year = if args[1] == "setup" {
            if args.len() >= 3 {
                args[2].parse().unwrap_or(current_year)
            } else {
                current_year
            }
        } else {
            args[1].parse().unwrap_or(current_year)
        };

        println!("Generating scaffold for Year {} Days 1-25...", year);
        for i in 1..=25 {
            generate_day(year, i);
        }
        println!("All done.");
        return;
    }

    if args.iter().any(|a| a == "run-all") {
        let release = args.iter().any(|a| a == "--release");
        let year = args.iter()
            .filter(|a| *a != "run-all" && *a != "--release")
            .find_map(|a| a.parse::<u16>().ok())
            .unwrap_or(current_year);

        run_all_solved(year, release);
        return;
    }

    // argument parsing
    let (year, day_num) = match args.len() {
        2 => {
            let arg = &args[1];
            if arg.contains('-') {
                let parts: Vec<&str> = arg.split('-').collect();
                let y: u16 = parts[0].parse().expect("Invalid year in binary name");
                // handle "day01" or just "01" at the end
                let d_str = parts.last().unwrap().trim_start_matches("day");
                let d: u8 = d_str.parse().expect("Invalid day in binary name");
                (y, d)
            } else {
                // Could be a day (1-12) or a mistake (2025).
                let val: u32 = arg.parse().expect("Invalid argument number");

                if val > 12 {
                    // it's too big to be a day so it's probably a year provided without a day.
                    eprintln!("Error: Argument '{}' is too large to be a day (1-25).", val);
                    eprintln!(
                        "Did you mean to specify a year? Use format: cargo run -- {} 01",
                        val
                    );
                    std::process::exit(1);
                }

                (current_year, val as u8)
            }
        }
        3 => {
            // explicit "year day" format
            let y = args[1].parse().unwrap_or(current_year);
            let d = args[2].parse().expect("Invalid day number");
            (y, d)
        }
        _ => {
            eprintln!("Usage: cargo run -- [year] <day|setup>");
            eprintln!("       cargo run -- 2025-day01");
            std::process::exit(1);
        }
    };

    generate_day(year, day_num);

    let bin_name = format!("{}-day{:02}", year, day_num);
    println!("Generated successfully!");
    println!("Run the day with:");
    println!("cargo run --bin {}", bin_name);
}

fn generate_day(year: u16, day: u8) {
    let day_padded = format!("day{:02}", day);
    let dir_path = format!("src/bin/{}", year);
    let file_path = format!("{}/{}.rs", dir_path, day_padded);
    let path = Path::new(&file_path);

    if path.exists() {
        // if file exists don't overwrite it just make sure Cargo.toml is up to date
        println!("File {} already exists. Skipping creation.", file_path);
    } else {
        println!("Creating {}...", file_path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }

        // read template from file and substitute placeholders
        let template_path = Path::new("src/template.rs.template");
        let template_content = fs::read_to_string(template_path)
            .expect("Failed to read template file. Make sure src/template.rs.template exists.");
        
        let template = template_content
            .replace("YEAR", &year.to_string())
            .replace("DAY", &day.to_string());

        fs::write(path, template).unwrap();
    }

    // Append to Cargo.toml
    let cargo_toml_path = Path::new("Cargo.toml");
    let mut cargo_toml = fs::read_to_string(cargo_toml_path).unwrap();

    let bin_entry = format!(
        r#"
[[bin]]
name = "{}-day{:02}"
path = "src/bin/{}/day{:02}.rs"
"#,
        year, day, year, day
    );

    if !cargo_toml.contains(&format!("name = \"{}-day{:02}\"", year, day)) {
        cargo_toml.push_str(&bin_entry);
        fs::write(cargo_toml_path, cargo_toml).unwrap();
        println!("Registered {}-day{:02} in Cargo.toml", year, day);
    }
}

fn get_template_for_day(year: u16, day: u8) -> Option<String> {
    let template_path = Path::new("src/template.rs.template");
    let template_content = fs::read_to_string(template_path).ok()?;
    
    Some(template_content
        .replace("YEAR", &year.to_string())
        .replace("DAY", &day.to_string()))
}

fn run_all_solved(year: u16, release: bool) {
    println!("Running all solved days for {}{}...\n", year, if release { " (release)" } else { "" });
    
    let mut solved_days = Vec::new();
    
    for day in 1..=12 {
        let file_path = format!("src/bin/{}/day{:02}.rs", year, day);
        let path = Path::new(&file_path);
        
        if !path.exists() {
            continue;
        }
        
        let actual_content = match fs::read_to_string(path) {
            Ok(content) => content,
            Err(_) => continue,
        };
        
        let template_content = match get_template_for_day(year, day) {
            Some(content) => content,
            None => continue,
        };
        
        // normalize line endings for comparison
        let actual_normalized = actual_content.replace("\r\n", "\n");
        let template_normalized = template_content.replace("\r\n", "\n");
        
        if actual_normalized != template_normalized {
            solved_days.push(day);
        }
    }
    
    if solved_days.is_empty() {
        println!("No solved days found for {}.", year);
        return;
    }
    
    println!("Found {} solved days: {:?}\n", solved_days.len(), solved_days);
    
    for day in solved_days {
        let bin_name = format!("{}-day{:02}", year, day);
        println!("=== Running {} ===", bin_name);
        
        let mut args = vec!["run", "--bin", &bin_name, "-q"];
        if release {
            args.insert(1, "--release");
        }
        
        let status = Command::new("cargo")
            .args(&args)
            .status();
        
        match status {
            Ok(s) if s.success() => println!(),
            Ok(s) => eprintln!("Day {} exited with: {}\n", day, s),
            Err(e) => eprintln!("Failed to run day {}: {}\n", day, e),
        }
    }
    
    println!("All done!");
}
