use std::future::Future;
use anyhow::{anyhow, Context};
use tokio::task::spawn;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

pub trait Actor: Send {
    type Req: Send;
    type Reply: Send;

    fn handle(&mut self, msg: Self::Req) -> impl Future<Output = Self::Reply> + Send;
}

// TODO: vvvvvv

pub fn actor_spawn<A: Actor + 'static>(actor: A) -> MailboxRef<A> {
    let (tx, rx) = mpsc::unbounded_channel::<(A::Req, oneshot::Sender<A::Reply>)>();

    let actor_ref = MailboxRef(tx);

    spawn(async move {
        let mut rx = rx;
        let mut actor = actor;
        loop {
            while let Some((msg, resp_tx)) = rx.recv().await {
                let resp = actor.handle(msg).await;
                let _ = resp_tx.send(resp);
            }
        }
    });

    actor_ref
}

pub struct MailboxRef<A: Actor>(
    mpsc::UnboundedSender<(A::Req, oneshot::Sender<A::Reply>)>
);

impl<A: Actor> Clone for MailboxRef<A> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A: Actor> MailboxRef<A> {
    pub async fn ask(&self, req: A::Req) -> anyhow::Result<A::Reply> {
        let (tx, rx) = oneshot::channel();
        self.0.send((req, tx)).map_err(|_| anyhow!("actor closed"))?;
        rx.await.context("actor closed")
    }
}
