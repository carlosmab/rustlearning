use std::env;
use std::fs;
use std::io::Error;
use std::process;
use std::collections::HashMap;


fn get_file_path() -> Option<String> {
    env::args().nth(1)
} 

fn get_file_content(path: &str) -> Result<Vec<String>, Error> {
    let text = fs::read_to_string(path)?; 
    Ok(text    
        .lines()
        .map(|line| line.to_string())
        .collect())
}

fn get_line_hash(line_string: &str) -> HashMap<&str, &str> {

    if line_string.contains("print ") {
        let args = line_string.split("print ").nth(1).unwrap();
        return HashMap::from([
            ("op", "print"),
            ("args", args)
        ]);
    }

    if line_string.contains("=") {
        let words: Vec<&str> = line_string.trim().split("=").collect();
        return HashMap::from([
            ("op", "assign"),
            ("var_name", words[0].trim()),
            ("value", words[1].trim())
        ]);
    }

    HashMap::new()
} 

fn get_program_hash(code_lines: &Vec<String>) -> Vec<HashMap<&str, &str>> {
    code_lines.iter().map(|line| get_line_hash(line)).collect()
}

fn main() {
    let Some(path) = get_file_path() else {
        eprintln!("Error: Please provide a file path.");
        process::exit(1)
    };

    let Ok(code_lines) = get_file_content(&path) else { 
        eprintln!("Error: The file doesn't exist or cannot be read.");
        process::exit(1)
    };

    let program_hash = get_program_hash(&code_lines);

    println!("{:?}", program_hash);

}
