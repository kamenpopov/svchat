use std::{net::{SocketAddr, TcpListener, TcpStream}, io::{ErrorKind, Read, Write}, sync::{Arc, Mutex, mpsc}, thread::{self, sleep}, time::Duration, collections::HashMap, mem::size_of_val};

use chrono::Utc;
use tui::style::Color;

use crate::structs::{ClientMessage, RoomList, ServerMsg, Client};

fn handle_client(mut stream: TcpStream, addr: SocketAddr, tx: mpsc::Sender<ServerMsg>, roomlist: Arc<Mutex<RoomList>>, client_list: Arc<Mutex<HashMap<SocketAddr, Client>>>) {
	thread::spawn(move || loop {
		let mut buf_sz = [0; std::mem::size_of::<usize>()];

		match stream.read_exact(&mut buf_sz) {
			Ok(_) => {
				let json_sz = usize::from_be_bytes(buf_sz);
				println!("{}", json_sz);
				let mut msg_buf: Vec<u8> = vec![0; json_sz];
				match stream.read_exact(&mut msg_buf) {
					Ok(_) => {
						println!("{}", String::from_utf8(msg_buf.clone()).unwrap());
						let client_message: ClientMessage = serde_json::from_str(String::from_utf8(msg_buf).unwrap().as_str()).unwrap();
						println!("{}", client_message);
						match client_message {
							ClientMessage::ConnectionRequest {username, room} => {
								let client = Client {
									socket: stream.try_clone().unwrap(),
									addr,
									nickname: username,
									prefered_color: Color::White,
								};

								client_list.lock().unwrap().insert(addr, client);

								let mut roomlist = roomlist.lock().unwrap();
								if let Some(room) = roomlist.rooms.get_mut(&room) {
									room.add_client(addr);
								}
							}
							ClientMessage::Message(text) => {
								let client_list = client_list.lock().unwrap();
								if let Some(client) = client_list.get(&addr) {

									//todo - here the server has to create a Msg, with color, nick and other data.
									// tx.send(client_message.msg).unwrap();
									let msg = ServerMsg {
										content: text,
										sender: client.nickname.clone(),
										color: client.prefered_color,
										timestamp: Utc::now(),
									};

									tx.send(msg);
								}
							}
							_ => {
								todo!()
							}
						}
					}
					Err(ref err) if err.kind() == ErrorKind::WouldBlock => (),
					Err(_) => {
						println!("Closing connection with {}", addr);
						break;
					}
				}
			}
			Err(ref err) if err.kind() == ErrorKind::WouldBlock => (),
    		Err(_) => {
				println!("Closing connection with {}", addr);
				break;
			}
		}

		sleep(Duration::from_millis(100));
	});
}

pub fn start(port: &str) -> std::io::Result<()>{
	let listener = TcpListener::bind("127.0.0.1:".to_string() + port)?;
	listener.set_nonblocking(true)?;

	let room_list = Arc::new(Mutex::new(RoomList::default()));
	let client_list= Arc::new(Mutex::new(HashMap::new()));

	// let mut clients: HashMap<std::net::SocketAddr, Connection> = HashMap::new();

	let (tx, rx) = mpsc::channel::<ServerMsg>();

	let shared_tx = Arc::new(Mutex::new(tx));

	loop {
		if let Ok((socket, addr)) = listener.accept(){
			println!("Client connected! {}", addr);

			handle_client(socket, addr, shared_tx.lock().unwrap().clone(), Arc::clone(&room_list), Arc::clone(&client_list));
		}

		if let Ok(msg) = rx.try_recv() {
			for (_k, con) in client_list.lock().unwrap().iter_mut() {
				let outbound_json = serde_json::to_string(&msg).unwrap();
				let outbound = outbound_json.as_bytes();
				con.socket.write_all(&size_of_val(outbound).to_be_bytes()).unwrap();
				con.socket.write_all(outbound).map(|_| con).ok();
			}
		}

		sleep(Duration::from_millis(100));
	}
}
