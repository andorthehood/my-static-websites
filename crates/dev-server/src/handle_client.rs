use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;

pub(super) fn handle_client(mut stream: TcpStream, site_dir: &Path) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::new(5, 0)))?;

    let Some(path) = read_request_path(&mut BufReader::new(&mut stream))? else {
        return Ok(());
    };
    let path = path.trim_start_matches('/');

    // Construct the file path
    let mut file_path = site_dir.to_path_buf();

    // If path is empty or just "/", serve index.html
    if path.is_empty() {
        file_path.push("index.html");
    } else {
        file_path.push(path);
        // If the path doesn't have an extension, assume it's .html
        if file_path.extension().is_none() {
            file_path.set_extension("html");
        }
    }

    // Read the file and construct the response
    println!("File path: {}", file_path.display());
    let (status, contents) = match fs::canonicalize(&file_path).and_then(|path| {
        println!("Trying to serve file: {}", path.display());
        fs::read_to_string(path)
    }) {
        Ok(contents) => ("200 OK", contents),
        Err(e) => ("404 Not Found", format!("Failed to read file: {e}")),
    };

    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        contents.len()
    )?;
    stream.write_all(contents.as_bytes())?;
    stream.flush()
}

fn read_request_path(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = Vec::new();
    if reader.read_until(b'\n', &mut line)? == 0 {
        return Ok(None);
    }

    let request = String::from_utf8_lossy(&line);
    let path = request.split_whitespace().nth(1).unwrap_or("/").to_owned();

    // Consume all headers before closing the connection. Unread request bytes can
    // cause a TCP reset and truncate the response.
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        if line == b"\r\n" || line == b"\n" {
            return Ok(Some(path));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn consumes_request_headers_larger_than_one_read() {
        let request = format!(
            "GET /flight-diary.json HTTP/1.1\r\nHost: localhost\r\nCookie: {}\r\n\r\n",
            "x".repeat(1024)
        );
        let mut reader = BufReader::with_capacity(512, request.as_bytes());

        assert_eq!(
            read_request_path(&mut reader).unwrap().as_deref(),
            Some("/flight-diary.json")
        );
        assert!(reader.fill_buf().unwrap().is_empty());
    }

    #[test]
    fn waits_for_the_end_of_request_headers() {
        let mut request = &b"GET /bookmarks.json HTTP/1.1\r\nHost: localhost\r\n"[..];

        assert_eq!(read_request_path(&mut request).unwrap(), None);
    }
}
