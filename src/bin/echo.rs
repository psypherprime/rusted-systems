use clap::{ Arg, Command };

fn main() {
    let matches = Command::new("echo")
        .version("0.1.0")
        .author("psyfr")
        .about("rusted-unix")
        .arg(
            Arg::new("text")
                .value_name("TEXT")
                .help("Input text")
                .required(true)
        )
        .arg(
            Arg::new("omit_newline")
                .short('n')
                .help("Do not print newline")
                .num_args(0)
        )
        .get_matches();

    let text: Vec<String> = matches.get_many::<String>("text").unwrap_or_default().cloned().collect();
    let omit_newline = matches.contains_id("omit_newline");

    print!("{}{}", text.join(""),  if omit_newline { "\n" } else { "" });
}