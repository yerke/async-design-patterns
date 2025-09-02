use p01_actor::{Actor, actor_spawn};

struct Counter {
    count: i64,
}

enum Message {
    Inc { amount: i64 },
}

#[derive(Debug, PartialEq, Eq)]
enum Response {
    Value { amount: i64 },
}

impl Actor for Counter {
    type Req = Message;
    type Reply = Response;

    async fn handle(&mut self, msg: Message) -> Self::Reply {
        match msg {
            Message::Inc { amount } => {
                self.count += amount;
                Response::Value { amount: self.count }
            }
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Spawn the actor and obtain its reference
    let actor_ref1 = actor_spawn(Counter { count: 0 });

    // Send messages to the actor
    let count = actor_ref1.ask(Message::Inc { amount: 42 }).await?;
    assert_eq!(count, Response::Value { amount: 42 });

    let actor_ref1_clone = actor_ref1.clone();
    let count = actor_ref1_clone.ask(Message::Inc { amount: 8 }).await?;
    assert_eq!(count, Response::Value { amount: 50 });

    let actor_ref2 = actor_spawn(Counter { count: 0 });
    let count = actor_ref2.ask(Message::Inc { amount: 10 }).await?;
    assert_eq!(count, Response::Value { amount: 10 });

    let count = actor_ref1.ask(Message::Inc { amount: 5 }).await?;
    assert_eq!(count, Response::Value { amount: 55 });

    Ok(())
}
