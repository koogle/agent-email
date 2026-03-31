use std::sync::RwLock;

use agent_email_types::message::{Message, MessageStatus, Source};

pub struct Store {
    messages: RwLock<Vec<Message>>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            messages: RwLock::new(Vec::new()),
        }
    }

    pub fn insert(&self, message: Message) {
        let mut msgs = self.messages.write().unwrap();
        msgs.push(message);
    }

    pub fn list(&self, source: Option<Source>, include_all: bool) -> Vec<Message> {
        let msgs = self.messages.read().unwrap();
        msgs.iter()
            .filter(|m| {
                if let Some(src) = source {
                    if m.source != src {
                        return false;
                    }
                }
                if !include_all && m.status == MessageStatus::Archived {
                    return false;
                }
                true
            })
            .cloned()
            .collect()
    }

    pub fn get(&self, id: &str) -> Option<Message> {
        let msgs = self.messages.read().unwrap();
        msgs.iter().find(|m| m.id == id).cloned()
    }

    pub fn mark_read(&self, id: &str) -> bool {
        let mut msgs = self.messages.write().unwrap();
        if let Some(msg) = msgs.iter_mut().find(|m| m.id == id) {
            msg.status = MessageStatus::Read;
            true
        } else {
            false
        }
    }

    pub fn archive(&self, id: &str) -> bool {
        let mut msgs = self.messages.write().unwrap();
        if let Some(msg) = msgs.iter_mut().find(|m| m.id == id) {
            msg.status = MessageStatus::Archived;
            true
        } else {
            false
        }
    }

    pub fn unread_count(&self) -> u64 {
        let msgs = self.messages.read().unwrap();
        msgs.iter()
            .filter(|m| m.status == MessageStatus::Unread)
            .count() as u64
    }
}
