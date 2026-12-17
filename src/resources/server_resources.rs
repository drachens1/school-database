use std::sync::Arc;
use sysinfo::System;
use crate::{logging::logger::Logger, session::session_manager::SessionManager};


pub struct ServerResources {
    logger: Arc<Logger>,

    commands: UsageHistory<u32>,
    ram: UsageHistory<f32>,
    disk: UsageHistory<f32>,

    sys: System,
}

impl ServerResources {
    pub fn update(&mut self, session_manager: &SessionManager) {
        self.ram.add(self.sys.used_memory() as f32 / self.sys.total_memory() as f32);
        self.disk.add(0.0);
    }

    pub fn get_recent_commands(&self) -> [u32; 10] {
        self.commands.last_10(0)
    }
    pub fn get_recent_ram(&self) -> [f32; 10] {
        self.ram.last_10(0.)
    }
    pub fn get_recent_disk(&self) -> [f32; 10] {
        self.disk.last_10(0.)
    }
}

pub struct UsageHistory<T> {
    current: [T; 10],
    current_pos: usize,
}

impl<T: Copy> UsageHistory<T> {
    pub fn add(&mut self, t: T) {
        self.current[self.current_pos] = t;
        self.current_pos+=1;
    }

    pub fn last_10(&self, t: T) -> [T; 10] {
        let mut created = [t; 10];

        for i in self.current_pos..10 {
            created[i] = created[i-self.current_pos];
        }

        for i in 0..self.current_pos {
            created[i] = created[i+self.current_pos];
        }

        created
    }
}



