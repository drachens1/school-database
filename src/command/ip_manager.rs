use std::{collections::HashSet, net::SocketAddr};


#[derive(Default)]
pub struct IpManager {
    blocked_ips: HashSet<SocketAddr>
}

impl IpManager {
    pub fn is_blocked_addr(&self, addr: &SocketAddr) -> bool {
        self.blocked_ips.contains(addr)
    }
    
    pub fn add_blocked_addr(&mut self, addr: SocketAddr) {
        self.blocked_ips.insert(addr);
    }

    pub fn remove_blocked_addr(&mut self, addr: &SocketAddr) {
        self.blocked_ips.remove(addr);
    }
}

