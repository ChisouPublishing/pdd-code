// Chapter 10 — Order state machine: legal transitions and an invariant.
// 第10章 — 注文の状態機械：合法な遷移と不変条件。
//
// Four states, four legal transitions:
//   Created → Paid, Created → Cancelled, Paid → Shipped, Paid → Cancelled.
// Illegal examples the proof rejects: Created → Shipped (skips payment),
// Shipped → Shipped (ships twice), Cancelled → Shipped.
use vstd::prelude::*;

verus! {

// region: states
pub enum OrderState {
    Created,
    Paid,
    Shipped,
    Cancelled,
}

pub open spec fn can_transition(from: OrderState, to: OrderState) -> bool {
    match (from, to) {
        (OrderState::Created, OrderState::Paid) => true,
        (OrderState::Created, OrderState::Cancelled) => true,
        (OrderState::Paid, OrderState::Shipped) => true,
        (OrderState::Paid, OrderState::Cancelled) => true,
        _ => false,
    }
}
// endregion: states

// region: order
pub struct Order {
    pub state: OrderState,
    pub ship_count: u32,
}

// The invariant: an order is shipped at most once, and "Shipped" and
// "shipped once" mean the same thing.
pub open spec fn order_inv(o: Order) -> bool {
    &&& o.ship_count <= 1
    &&& (o.state == OrderState::Shipped <==> o.ship_count == 1)
    &&& (o.state == OrderState::Created ==> o.ship_count == 0)
    &&& (o.state == OrderState::Paid ==> o.ship_count == 0)
}
// endregion: order

// region: ship
pub fn ship(o: &mut Order) -> (ok: bool)
    requires
        order_inv(*old(o)),
    ensures
        order_inv(*final(o)),
        ok <==> can_transition(old(o).state, OrderState::Shipped),
        ok ==> final(o).state == OrderState::Shipped,
        !ok ==> *final(o) == *old(o),
{
    match o.state {
        OrderState::Paid => {
            o.state = OrderState::Shipped;
            o.ship_count = o.ship_count + 1;
            true
        },
        _ => false,
    }
}
// endregion: ship

// region: pay_cancel
pub fn pay(o: &mut Order) -> (ok: bool)
    requires
        order_inv(*old(o)),
    ensures
        order_inv(*final(o)),
        ok <==> can_transition(old(o).state, OrderState::Paid),
        ok ==> final(o).state == OrderState::Paid,
        !ok ==> *final(o) == *old(o),
{
    match o.state {
        OrderState::Created => {
            o.state = OrderState::Paid;
            true
        },
        _ => false,
    }
}

pub fn cancel(o: &mut Order) -> (ok: bool)
    requires
        order_inv(*old(o)),
    ensures
        order_inv(*final(o)),
        ok <==> can_transition(old(o).state, OrderState::Cancelled),
        ok ==> final(o).state == OrderState::Cancelled,
        !ok ==> *final(o) == *old(o),
{
    match o.state {
        OrderState::Created | OrderState::Paid => {
            o.state = OrderState::Cancelled;
            true
        },
        _ => false,
    }
}
// endregion: pay_cancel

} // verus!
