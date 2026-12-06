use std::io::{self, Write};

#[derive(Debug)]
pub struct EchoConfig {
    pub text: Vec<String>,
    pub omit_newline: bool,
}

pub fn run<W: Write>(mut writer: W, echo_config: EchoConfig) -> io::Result<()> {
    for (i, word) in echo_config.text.iter().enumerate() {
        if i > 0 {
            write!(writer, " ")?;
        }
        write!(writer, "{}", word)?;
    }

    if !echo_config.omit_newline {
        writeln!(writer)?;
    }

    writer.flush()
}

