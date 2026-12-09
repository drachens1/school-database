use tokio::task::JoinHandle;


pub struct SessionManager {
    sessions: Vec<SessionThread>,
}
impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: vec![]
        }
    }

    pub fn add_session(&mut self, session: SessionThread) {
        self.sessions.push(session);
    }
    
    pub fn sessions(&self) -> &Vec<SessionThread> {
        &self.sessions
    }
}

pub struct SessionThread {
    pub handle: JoinHandle<()>
}
