use std::io::{self, BufRead, Write};
use std::net::TcpStream;

fn main() -> Result<(), io::Error> {
    let mut stream = TcpStream::connect("127.0.0.1:7878")?;
    println!("Connected to server at 127.0.0.1:7878");
    println!("Type messages and press Enter (Ctrl+C to quit):\n");
    
    let stdin = io::stdin();
    let mut reader = io::BufReader::new(stream.try_clone()?);
    
    for line in stdin.lock().lines() {
        let line = line?;
        
        // Send message to server
        writeln!(stream, "{}", line)?;
        stream.flush()?;
        
        // Read response from server
        let mut response = String::new();
        reader.read_line(&mut response)?;
        print!("Server echo: {}", response);
    }
    
    Ok(())
}