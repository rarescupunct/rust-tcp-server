use std::{
	io::{self, BufRead, Write},
	net::{TcpListener, TcpStream},
	thread
};

//Create a new binary project tcp-server
//
//Implement a basic TCP server that listens for connections on a given port (you can use 127.0.0.1:7878 or any other port that you like).
//
//Implement a loop that would read data from a TcpStream one line at a time. We assume that lines are separated by a \n character.
//
//Add writing the received line back to the stream. Resolve potential borrow checker issues using standard library APIs.
//
//Use Rust's thread API to add support for multiple connections.

fn handle_client(mut stream: TcpStream) -> Result<(), io::Error> {
	println!("New connection from: {}", stream.peer_addr()?);
	
	let reader_stream = stream.try_clone()?;
	let reader = io::BufReader::new(reader_stream);
	
	for line in reader.lines(){
		let line = line?;
		println!("Received: {}", line);
		
		writeln!(stream, "{}", line)?;
		stream.flush()?;
	}
	
	println!("Connection closed!");
	Ok(())
}

fn main() -> Result<(), io::Error> {
	let listener = TcpListener::bind("127.0.0.1:7878")?;
	println!("Server listening on localhost 7878");
	
	
	for stream in listener.incoming() {
		handle_client(stream?);
	}
	Ok(())
}