use crate::session::session::Session;


pub struct SessionManager {
    sessions: Vec<Session>,
}
impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: vec![]
        }
    }

    pub fn add_session(&mut self, session: Session) {
        self.sessions.push(session);
    }
}
