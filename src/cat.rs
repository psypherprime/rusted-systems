use std::fs::File;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub struct CatConfig {
    pub filepath: Vec<PathBuf>,
    pub number_blank_line: bool,
    pub number_line: bool,
}

pub fn open(path: &Path) -> io::Result<Box<dyn BufRead>> {
    if path == Path::new("-") {
        Ok(Box::new(io::BufReader::new(io::stdin())))
    } else {
        Ok(Box::new(io::BufReader::new(File::open(path)?)))
    }
}

pub fn run<W, E>(
    config: CatConfig,
    mut out_handle: W,
    mut err_handle: E,
) -> std::io::Result<bool>
where
W: Write,
E: Write, {
    let mut had_errors = false;
    let mut line_num: usize = 1;

    let paths = if config.filepath.is_empty() {
        vec![PathBuf::from("-")]
    } else {
        config.filepath
    };

    for path in &paths {
        let mut reader = match open(path) {
            Ok(reader) => reader,
            Err(err) => {
                writeln!(err_handle, "{}: {}", path.display(), err)?;
                had_errors = true;
                continue;
            }
        };

        if let Err(err) = print_stream(
            &mut reader,
            &mut out_handle,
            config.number_blank_line,
            config.number_line,
            &mut line_num,
        ) {
            writeln!(err_handle, "{}: {}", path.display(), err)?;
            had_errors = true;
        }
    }

    Ok(had_errors)
}

fn print_stream<R, W>(
    reader: &mut R,
    writer: &mut W,
    number_blank_line: bool,
    number_line: bool,
    line_num: &mut usize,
) -> io::Result<()>
where
    R: BufRead + ?Sized,
    W: Write,
{
    let mut buf =String::new();

    loop {
        buf.clear();
        let bytes = reader.read_line(&mut buf)?;
        if bytes == 0 {
            break;
        }

        let is_blank = buf == "\n" || buf == "\r\n";

        if number_blank_line {
            if is_blank {
                write!(writer, "{}", buf)?;
            } else {
                write!(writer, "{:>6}\t\n{buf}", *line_num)?;
                *line_num += 1;
            }
        } else if number_line {
            write!(writer, "{:>6}\t\n{buf}", *line_num)?;
            *line_num += 1;
        } else {
            write!(writer, "{}", buf)?;
        }
    }

    Ok(())
}