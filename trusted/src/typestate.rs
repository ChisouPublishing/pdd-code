//! Chapter 10.1: Typestate in plain Rust. The type system makes
//! `ship` uncallable on an unpaid order — but it cannot stop two copies of
//! the same order id (e.g. loaded twice from a database) from both being
//! shipped. That cross-call fact needs the invariant in
//! `verus/ch10_order_state.rs` (or a database constraint).
//!
//! ```compile_fail
//! use pdd_trusted::typestate::Order;
//! let o = Order::new(1);
//! o.ship(); // error: `ship` exists only on Order<Paid>
//! ```

use std::marker::PhantomData;

pub struct Created;
pub struct Paid;
pub struct Shipped;

pub struct Order<S> {
    pub id: u64,
    _state: PhantomData<S>,
}

impl Order<Created> {
    pub fn new(id: u64) -> Self {
        Order { id, _state: PhantomData }
    }
    pub fn pay(self) -> Order<Paid> {
        Order { id: self.id, _state: PhantomData }
    }
}

impl Order<Paid> {
    pub fn ship(self) -> Order<Shipped> {
        Order { id: self.id, _state: PhantomData }
    }
}
