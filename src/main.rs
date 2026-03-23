use std::fs::File;
use std::error::Error;
use std::io::{BufReader, BufRead};
use std::env;

#[derive(Debug)]
struct CsvModel {
    nom: String,
    age: u32,
    ville: String,
}

//parse the csv file and return a vector of CsvModel
fn parse_csv(file: &str) -> Result<Vec<CsvModel>, Box<dyn Error>> {
    let f = File::open(file)?;
    let reader = BufReader::new(f);
    let mut resultats = Vec::new();

    for line in reader.lines().skip(1) { //skip the header line
        let line = line?;
        let parsed_line = parse_line(&line)?;
        resultats.push(parsed_line);
    }

    Ok(resultats)
}

//parse a single line of the csv file and return a CsvModel
fn parse_line(line: &str) -> Result<CsvModel, Box<dyn Error>> {
    let fields: Vec<&str> = line.split(',').map(|s| s.trim()).collect();

    if fields.len() != 3 {
        return Err(format!("Invalid number of fields: {}", fields.len()).into());
    }

    Ok(CsvModel {
        nom: fields[0].to_string(),
        age: fields[1].parse::<u32>()?,
        ville: fields[2].to_string(),
    })
}

//main function to parse the csv file and print the results
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_csv>", args[0]);
        std::process::exit(1);
    }
    
    let resultats = parse_csv(&args[1])?;
    
    for person in &resultats {
        println!("Name: {}, Age: {}, City: {}", person.nom, person.age, person.ville);
    }
    
    Ok(())
}