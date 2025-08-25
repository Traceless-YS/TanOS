use spin::Mutex;
use alloc::collections::VecDeque;
use alloc::vec::Vec;

#[derive(Debug, Clone, Copy)]
pub enum Protocol {
    TCP = 6,
    UDP = 17,
    ICMP = 1,
}

#[derive(Debug, Clone)]
pub struct Packet {
    pub data: Vec<u8>,
    pub protocol: Protocol,
    pub source_ip: [u8; 4],
    pub dest_ip: [u8; 4],
    pub source_port: u16,
    pub dest_port: u16,
}

#[derive(Debug, Clone)]
pub struct Socket {
    pub local_ip: [u8; 4],
    pub local_port: u16,
    pub remote_ip: [u8; 4],
    pub remote_port: u16,
    pub protocol: Protocol,
    pub state: SocketState,
    pub receive_queue: VecDeque<Packet>,
    pub send_queue: VecDeque<Packet>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketState {
    Closed,
    Listen,
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    Closing,
    TimeWait,
    CloseWait,
    LastAck,
}

pub struct NetworkStack {
    pub sockets: Vec<Socket>,
    pub local_ip: [u8; 4],
    pub routing_table: Vec<Route>,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub destination: [u8; 4],
    pub gateway: [u8; 4],
    pub netmask: [u8; 4],
    pub interface: u32,
}

impl NetworkStack {
    pub fn new() -> Self {
        Self {
            sockets: Vec::new(),
            local_ip: [192, 168, 1, 1], // Default IP
            routing_table: Vec::new(),
        }
    }

    pub fn create_socket(&mut self, protocol: Protocol, local_port: u16) -> Result<usize, &'static str> {
        let socket = Socket {
            local_ip: self.local_ip,
            local_port,
            remote_ip: [0, 0, 0, 0],
            remote_port: 0,
            protocol,
            state: SocketState::Closed,
            receive_queue: VecDeque::new(),
            send_queue: VecDeque::new(),
        };
        
        self.sockets.push(socket);
        Ok(self.sockets.len() - 1)
    }

    pub fn bind(&mut self, socket_id: usize, ip: [u8; 4], port: u16) -> Result<(), &'static str> {
        if let Some(socket) = self.sockets.get_mut(socket_id) {
            socket.local_ip = ip;
            socket.local_port = port;
            Ok(())
        } else {
            Err("Socket not found")
        }
    }

    pub fn connect(&mut self, socket_id: usize, remote_ip: [u8; 4], remote_port: u16) -> Result<(), &'static str> {
        if let Some(socket) = self.sockets.get_mut(socket_id) {
            socket.remote_ip = remote_ip;
            socket.remote_port = remote_port;
            socket.state = SocketState::SynSent;
            Ok(())
        } else {
            Err("Socket not found")
        }
    }

    pub fn send(&mut self, socket_id: usize, data: &[u8]) -> Result<(), &'static str> {
        if let Some(socket) = self.sockets.get_mut(socket_id) {
            if socket.state != SocketState::Established {
                return Err("Socket not connected");
            }

            let packet = Packet {
                data: data.to_vec(),
                protocol: socket.protocol,
                source_ip: socket.local_ip,
                dest_ip: socket.remote_ip,
                source_port: socket.local_port,
                dest_port: socket.remote_port,
            };

            socket.send_queue.push_back(packet);
            Ok(())
        } else {
            Err("Socket not found")
        }
    }

    pub fn receive(&mut self, socket_id: usize) -> Result<Vec<u8>, &'static str> {
        if let Some(socket) = self.sockets.get_mut(socket_id) {
            if let Some(packet) = socket.receive_queue.pop_front() {
                Ok(packet.data)
            } else {
                Err("No data available")
            }
        } else {
            Err("Socket not found")
        }
    }
}

lazy_static! {
    pub static ref NETWORK_STACK: Mutex<NetworkStack> = Mutex::new(NetworkStack::new());
}

// Network utility functions
pub fn ip_to_string(ip: [u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

pub fn parse_ip(ip_str: &str) -> Result<[u8; 4], &'static str> {
    let parts: Vec<&str> = ip_str.split('.').collect();
    if parts.len() != 4 {
        return Err("Invalid IP format");
    }

    let mut ip = [0u8; 4];
    for (i, part) in parts.iter().enumerate() {
        ip[i] = part.parse().map_err(|_| "Invalid IP octet")?;
    }

    Ok(ip)
}