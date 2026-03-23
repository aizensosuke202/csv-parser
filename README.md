# CSV Parser 🦀

A command-line CSV parser built in Rust. Reads a CSV file, parses each row into structured data, and prints the results with proper error handling.

## Features

- Reads CSV files efficiently using `BufReader`
- Skips header line automatically
- Parses and validates each row into structured data
- Returns meaningful errors using `Result` and `?`
- Accepts file path as a CLI argument

## Usage

```bash
cargo run -- path/to/file.csv
```

## CSV Format

The file must follow this structure:

```
nom,age,ville
Alice,30,Paris
Bob,25,Lyon
```

| Column | Type   | Description   |
|--------|--------|---------------|
| nom    | String | Person's name |
| age    | u32    | Person's age  |
| ville  | String | Person's city |

## Example Output

```
Name: Alice, Age: 30, City: Paris
Name: Bob, Age: 25, City: Lyon
Name: Sara, Age: 28, City: Marseille
```

## Error Handling

The parser returns an error if:
- The file path does not exist
- A row does not have exactly 3 fields
- The age field cannot be parsed as a valid number

## Built With

- Rust standard library (`std::fs`, `std::io`)
- No external dependencies
