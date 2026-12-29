// SPDX-License-Identifier: GPL-3.0-or-later

//! To hand a picture over to the card takes a phone's processor as long as everything before that. A thread does it
//! while the caller gets the rest of the window ready.

use std::sync::mpsc::{Receiver, SendError, Sender, channel};

type Order = (wgpu::Queue, wgpu::CommandEncoder);

pub(crate) struct Hand {
    orders: Sender<Order>,
    done: Receiver<()>,
    /// Is it still at it?
    busy: bool,
}

impl Hand {
    /// None if the system has no thread for it.
    pub fn new() -> Option<Hand> {
        let (orders, coming) = channel::<Order>();
        let (tell, done) = channel();
        // (it ends with the last sender)
        let work = move || {
            for order in coming {
                submit(order);
                if tell.send(()).is_err() {
                    break;
                }
            }
        };
        std::thread::Builder::new().name("3d hand".into()).spawn(work).ok()?;
        Some(Hand { orders, done, busy: false })
    }

    /// Nothing that the orders use may be written or handed over before [`Hand::wait`].
    pub fn give(&mut self, queue: &wgpu::Queue, encoder: wgpu::CommandEncoder) {
        self.wait();
        match self.orders.send((queue.clone(), encoder)) {
            Ok(()) => self.busy = true,
            Err(SendError(order)) => submit(order),
        }
    }

    /// Until the card has it.
    pub fn wait(&mut self) {
        if std::mem::take(&mut self.busy) {
            _ = self.done.recv();
        }
    }
}

fn submit((queue, encoder): Order) {
    queue.submit([encoder.finish()]);
}
