use std::{net::{SocketAddr, TcpListener, TcpStream}, sync::{Arc, Mutex, mpsc}, thread, collections::HashMap};

use chrono::Utc;
use tui::style::Color;

use crate::structs::{ClientMessage, RoomList, ServerMsg, Client, read_frame, write_frame};

fn handle_client(mut stream: TcpStream, addr: SocketAddr, tx: mpsc::Sender<(SocketAddr, ServerMsg)>, roomlist: Arc<Mutex<RoomList>>, client_list: Arc<Mutex<HashMap<SocketAddr, Client>>>) {
	thread::spawn(move || {
		loop {
			let frame = match read_frame(&mut stream) {
				Ok(frame) => frame,
				Err(_) => break,
			};

			println!("{}", String::from_utf8_lossy(&frame));
			let client_message: ClientMessage = match serde_json::from_slice(&frame) {
				Ok(client_message) => client_message,
				Err(err) => {
					println!("Invalid message from {}: {}", addr, err);
					break;
				}
			};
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

						tx.send((addr, msg));
					}
				}
				_ => {
					todo!()
				}
			}
		}

		println!("Closing connection with {}", addr);
		client_list.lock().unwrap().remove(&addr);
		for room in roomlist.lock().unwrap().rooms.values_mut() {
			room.client_list.remove(&addr);
		}
	});
}

pub fn start(port: &str) -> std::io::Result<()>{
	let listener = TcpListener::bind("127.0.0.1:".to_string() + port)?;

	let room_list = Arc::new(Mutex::new(RoomList::default()));
	let client_list: Arc<Mutex<HashMap<SocketAddr, Client>>> = Arc::new(Mutex::new(HashMap::new()));

	// let mut clients: HashMap<std::net::SocketAddr, Connection> = HashMap::new();

	let (tx, rx) = mpsc::channel::<(SocketAddr, ServerMsg)>();

	let shared_tx = Arc::new(Mutex::new(tx));

	let broadcast_list = Arc::clone(&client_list);
	thread::spawn(move || {
		for (from, msg) in rx {
			let outbound_json = serde_json::to_string(&msg).unwrap();
			for (addr, con) in broadcast_list.lock().unwrap().iter_mut() {
				if *addr != from {
					let _ = write_frame(&mut con.socket, outbound_json.as_bytes());
				}
			}
		}
	});

	loop {
		match listener.accept() {
			Ok((socket, addr)) => {
				println!("Client connected! {}", addr);

				handle_client(socket, addr, shared_tx.lock().unwrap().clone(), Arc::clone(&room_list), Arc::clone(&client_list));
			}
			Err(err) => println!("Failed to accept connection: {}", err),
		}
	}
}
