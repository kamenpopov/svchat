use std::{collections::{HashMap, HashSet}, fmt::Display, net::{SocketAddr, TcpStream}, path::PrefixComponent};

use chrono::{DateTime, Utc};
use serde::{Serialize, Deserialize};
use tui::style::Color;

#[derive(Serialize, Deserialize, Debug)]
pub enum ClientMessage {
	ConnectionRequest { username: String, room: String },
	Message(String),
	Nick(String),
	Color(Color),
}

impl Display for ClientMessage {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "ClientMessage: {:?}", self)
	}
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ServerMsg {
	pub content: String,
	pub sender: String,
	pub color: Color,
	pub timestamp: DateTime<Utc>
}

impl Default for ServerMsg {
	fn default() -> ServerMsg {
		ServerMsg {
			content: String::new(),
			sender: String::new(),
			color: Color::White,
			timestamp: Utc::now()
		}
	}
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ConnectionRequest {
	pub username: String,
	pub room: String
}

pub struct Client {
	pub socket: TcpStream,
	pub addr: SocketAddr,
	pub nickname: String,
	pub prefered_color: Color,
}

impl Client {
	fn new(socket: TcpStream, addr: SocketAddr, nickname: String, prefered_color: Option<Color>) -> Self {

		Client {
			socket,
			addr,
			nickname,
			prefered_color: prefered_color.unwrap_or(Color::White)
		}
	}
}

pub struct ClientList {
	pub clients: HashMap<SocketAddr, Client>,
}

impl ClientList {
	fn add(&mut self, addr: SocketAddr, client: Client) {
		self.clients.insert(addr, client);
	}
}
#[derive(Default)]
pub struct Room {
	pub client_list: HashSet<SocketAddr>,
	//todo room options
}

impl Room {
	pub fn add_client(&mut self, addr: SocketAddr) {
		self.client_list.insert(addr);
	}
}

pub struct RoomList {
	pub rooms: HashMap<String, Room>
}

impl Default for RoomList {
	fn default() -> Self {
		let mut rooms = HashMap::new();
		rooms.insert(String::from("_default"), Room::default());
        Self { rooms }
    }
}

