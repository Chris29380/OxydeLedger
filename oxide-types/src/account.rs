use serde::{Deserialize, Serialize};
use crate::Aggregate;

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
pub struct Account {
    pub balance: i64,
    pub name: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum AccountEvent {
    Created { name: String },
    Deposited { amount: i64 },
    Withdrawn { amount: i64 },
}

impl Aggregate for Account {
    type Event = AccountEvent;
    type Error = String;

    fn aggregate_type() -> &'static str {
        "account"
    }

    fn apply(&mut self, event: Self::Event) {
        match event {
            AccountEvent::Created { name } => {
                self.name = name;
            }
            AccountEvent::Deposited { amount } => {
                self.balance += amount;
            }
            AccountEvent::Withdrawn { amount } => {
                self.balance -= amount;
            }
        }
    }
}
