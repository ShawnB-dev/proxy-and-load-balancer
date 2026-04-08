use tokio::net::TcpStream;
use tokio::io;

pub async fn proxy(mut client_stream: TcpStream, backend_addr: String) -> io::Result<()> {
    let mut backend_stream = TcpStream::connect(backend_addr).await?;
    
    // Efficiently copy bidirectional data between client and backend
    let (mut client_reader, mut client_writer) = client_stream.split();
    let (mut backend_reader, mut backend_writer) = backend_stream.split();

    let client_to_backend = io::copy(&mut client_reader, &mut backend_writer);
    let backend_to_client = io::copy(&mut backend_reader, &mut client_writer);

    tokio::try_join!(client_to_backend, backend_to_client)?;
    Ok(())
}