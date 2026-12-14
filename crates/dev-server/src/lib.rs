mod handle_client;

use std::{io, net::TcpListener, path::Path};

/// Serves the generated files in `site_dir` at the given address.
pub fn listen(address: &str, site_dir: &Path) -> io::Result<()> {
    println!("Starting server on http://{address}");
    let listener = TcpListener::bind(address)?;
    println!("Server is ready and listening for connections!");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                if let Err(e) = handle_client::handle_client(stream, site_dir) {
                    eprintln!("Error handling client: {e}");
                }
            }
            Err(e) => {
                eprintln!("Error accepting connection: {e}");
            }
        }
    }
    Ok(())
}
