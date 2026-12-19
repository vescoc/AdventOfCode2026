#![no_std]

use core::cmp;
use core::fmt::Debug;
use core::marker;
use core::mem;
use core::mem::MaybeUninit;
use core::ops;
use core::range::{RangeFrom, RangeFromIter};

pub type ID = usize;

pub trait Cost
where
    Self: Copy,
    Self: ops::Add<Output = Self>,
    Self: cmp::Ord + cmp::PartialOrd,
{
    const MAX: Self;
    const INITIAL: Self;
}

macro_rules! define_cost {
    ($t:ty, $max:expr, $initial:expr) => {
        impl Cost for $t {
            const MAX: Self = $max;
            const INITIAL: Self = $initial;
        }
    };

    (u16) => {
        define_cost!(u16, u16::MAX, u16::MIN);
    };

    (u32) => {
        define_cost!(u32, u32::MAX, u32::MIN);
    };

    (u64) => {
        define_cost!(u64, u64::MAX, u64::MIN);
    };

    (usize) => {
        define_cost!(usize, usize::MAX, usize::MIN);
    };
}

define_cost!(u16);
define_cost!(u32);
define_cost!(u64);
define_cost!(usize);

pub trait Graph {
    type State;
    type Cost;

    fn successors(&self, current: &Self::State, emit: impl FnMut(Self::State, Self::Cost));
}

#[derive(Debug)]
struct Sma<const SIZE: usize, const BF: usize, G, H, State, Cost> {
    _data: marker::PhantomData<G>,
    h: H,
    live: usize,
    counter: RangeFromIter<u64>,
    nodes_len: usize,
    nodes: [MaybeUninit<Node<BF, State, Cost>>; SIZE],
    free_len: usize,
    free: [ID; SIZE],
    opens_len: usize,
    opens: [ID; SIZE],
    leaves_len: usize,
    leaves: [ID; SIZE],
}

#[derive(Debug)]
struct Node<const SIZE: usize, State, Cost> {
    seq: usize,
    goal: bool,
    pending: bool,
    state: State,
    parent: Option<ID>,
    time: u64,
    depth: usize,
    g: Cost,
    f: Cost,
    h: Cost,
    children_len: usize,
    children: [ID; SIZE],
    forgotten_len: usize,
    forgotten: [(ID, Cost); SIZE],
}

impl<const SIZE: usize, const BF: usize, G, H, State, C> Sma<SIZE, BF, G, H, State, C>
where
    State: Eq,
    H: FnMut(&State) -> C,
    C: Cost,
{
    fn make_node(&mut self, seq: usize, state: State, parent: Option<ID>, g: C, goal: bool) -> ID {
        let depth = parent.map_or_default(|parent_id| self.node(parent_id).depth + 1);
        let h = (self.h)(&state);
        let time = self.counter.next().unwrap();
        let pending = true;

        let id = if let Some(id) = self.pop_free() {
            let node = self.node_mut(id);

            node.goal = goal;
            node.pending = pending;
            node.seq = seq;
            node.state = state;
            node.parent = parent;
            node.time = time;
            node.depth = depth;
            node.g = g;
            node.h = h;
            node.f = C::INITIAL;
            node.children_len = 0;
            node.forgotten_len = 0;

            id
        } else {
            self.push_node(Node {
                goal,
                pending,
                seq,
                state,
                parent,
                time,
                depth,
                g,
                h,
                f: C::INITIAL,
                children_len: 0,
                children: [0; BF],
                forgotten_len: 0,
                forgotten: [(0, Cost::MAX); BF],
            })
        };

        self.live += 1;

        self.push_leaf(id);

        self.push_open(id);
        if let Some(parent_id) = parent {
            debug_assert_ne!(parent_id, id);
            self.node_mut(parent_id).add_child(id);
            self.remove_leaf(parent_id);
        }

        id
    }

    fn free_node(&mut self, id: ID) {
        self.push_free(id);
        self.live -= 1;
    }

    fn node(&self, id: ID) -> &Node<BF, State, C> {
        // SAFETY: id is internal handled
        unsafe { self.nodes[id].assume_init_ref() }
    }

    fn node_mut(&mut self, id: ID) -> &mut Node<BF, State, C> {
        // SAFETY: id is internal handled
        unsafe { self.nodes[id].assume_init_mut() }
    }

    fn push_node(&mut self, node: Node<BF, State, C>) -> ID {
        let id = self.nodes_len;

        self.nodes[id].write(node);

        self.nodes_len += 1;

        id
    }

    fn pop_free(&mut self) -> Option<ID> {
        if self.free_len > 0 {
            self.free_len -= 1;

            let id = self.free[self.free_len];

            Some(id)
        } else {
            None
        }
    }

    fn push_free(&mut self, id: ID) {
        self.free[self.free_len] = id;
        self.free_len += 1;
    }

    fn remove_open(&mut self, id: ID) {
        if let Some(index) = self
            .opens
            .iter()
            .take(self.opens_len)
            .position(|open_id| *open_id == id)
        {
            if index < self.opens_len - 1 {
                // swap remove
                self.opens[index] = self.opens[self.opens_len - 1];
            }
            self.opens_len -= 1;
        }
    }

    fn push_open(&mut self, id: ID) {
        if self
            .opens
            .iter()
            .take(self.opens_len)
            .all(|open_id| *open_id != id)
        {
            self.opens[self.opens_len] = id;
            self.opens_len += 1;
        }
    }

    fn pop_open(&mut self) -> Option<ID> {
        let (index, &id) = self
            .opens
            .iter()
            .take(self.opens_len)
            .enumerate()
            .min_by_key(|(_, id)| {
                let node = self.node(**id);
                (
                    node.priority().unwrap_or(Cost::MAX),
                    cmp::Reverse(node.time),
                )
            })?;
        if index < self.opens_len - 1 {
            // swap remove
            self.opens[index] = self.opens[self.opens_len - 1];
        }
        self.opens_len -= 1;

        Some(id)
    }

    fn push_leaf(&mut self, id: ID) {
        if self
            .leaves
            .iter()
            .take(self.leaves_len)
            .all(|leaf_id| *leaf_id != id)
        {
            self.leaves[self.leaves_len] = id;
            self.leaves_len += 1;
        }
    }

    fn pop_leaf(&mut self, current_id: ID) -> Option<ID> {
        let (index, &id) = self
            .leaves
            .iter()
            .take(self.leaves_len)
            .enumerate()
            .filter(|(_, id)| {
                **id != current_id && **id != 0 && {
                    let node = self.node(**id);
                    node.children_len == 0
                }
            })
            .max_by_key(|(_, id)| {
                let node = self.node(**id);
                (node.f, cmp::Reverse(node.time))
            })?;
        if index < self.leaves_len - 1 {
            // swap remove
            self.leaves[index] = self.leaves[self.leaves_len - 1];
        }
        self.leaves_len -= 1;

        Some(id)
    }

    fn remove_leaf(&mut self, id: ID) {
        if let Some(index) = self
            .leaves
            .iter()
            .take(self.leaves_len)
            .position(|leaf| *leaf == id)
        {
            if index < self.leaves_len - 1 {
                // swap remove
                self.leaves[index] = self.leaves[self.leaves_len - 1];
            }
            self.leaves_len -= 1;
        }
    }

    fn on_path(&self, mut id: ID, state: &State) -> bool {
        loop {
            let node = self.node(id);
            if node.state == *state {
                return true;
            }

            let Some(parent_id) = node.parent else {
                return false;
            };

            debug_assert_ne!(parent_id, id);

            id = parent_id;
        }
    }

    fn prune(&mut self, memory: usize, current_id: ID) -> bool {
        while self.live > memory {
            let Some(leaf) = self.pop_leaf(current_id) else {
                return false;
            };

            self.forget(leaf);
        }

        true
    }

    fn forget(&mut self, id: ID) {
        self.remove_open(id);
        self.remove_leaf(id);

        let node = self.node(id);

        debug_assert_eq!(node.children_len, 0);

        let parent_id = node.parent.expect("cannot forget root");
        let forgotten = (node.seq, node.f);

        let parent = self.node_mut(parent_id);
        parent.remove_child(id);
        parent.add_forgotten(forgotten);
        if parent.children_len != 0 {
            self.remove_leaf(parent_id);
        } else {
            self.push_leaf(parent_id);
        }

        self.free_node(id);

        self.backup_node(parent_id);
        self.push_open(parent_id);
    }

    fn pop_forgotten(&mut self, id: ID) -> (usize, C) {
        let node = self.node_mut(id);
        let (index, &forgotten) = node
            .forgotten
            .iter()
            .take(node.forgotten_len)
            .enumerate()
            .min_by_key(|(_, (_, cost))| *cost)
            .expect("forgotten empty");
        if index < node.forgotten_len - 1 {
            // swap remove
            node.forgotten[index] = node.forgotten[node.forgotten_len - 1];
        }
        node.forgotten_len -= 1;

        forgotten
    }

    fn backup_node(&mut self, mut id: ID) {
        loop {
            let node = self.node(id);

            let f = node
                .children()
                .map(|id| self.node(id).f)
                .chain(node.forgotten_values())
                .min()
                .unwrap_or(Cost::MAX);
            if f == node.f {
                return;
            }

            let node = self.node_mut(id);

            node.f = f;

            let Some(parent_id) = node.parent else {
                return;
            };

            id = parent_id;
        }
    }

    #[expect(unused, reason = "debug/testing")]
    fn is_open(&self, id: ID) -> bool {
        self.opens
            .iter()
            .take(self.opens_len)
            .any(|open_id| *open_id == id)
    }

    #[expect(unused, reason = "debug/testing")]
    fn is_leaf(&self, id: ID) -> bool {
        self.leaves
            .iter()
            .take(self.leaves_len)
            .any(|leaf_id| *leaf_id == id)
    }

    #[expect(unused, reason = "debug/testing")]
    fn is_free_node(&self, id: ID) -> bool {
        self.free[..self.free_len].contains(&id)
    }

    #[expect(unused, reason = "debug/testing")]
    fn live_nodes(&self) -> impl Iterator<Item = usize> {
        (0..self.nodes_len).filter(|id| !self.is_free_node(*id))
    }
}

impl<const SIZE: usize, State, C> Node<SIZE, State, C>
where
    C: Cost,
{
    fn remove_child(&mut self, id: ID) {
        let index = self
            .children
            .iter()
            .take(self.children_len)
            .position(|child_id| *child_id == id)
            .expect("cannot find child");
        if index < self.children_len - 1 {
            // must maintain order
            self.children[index..self.children_len].rotate_left(1);
        }
        self.children_len -= 1;
    }

    fn add_child(&mut self, id: ID) {
        self.children[self.children_len] = id;
        self.children_len += 1;
    }

    fn children(&self) -> impl Iterator<Item = usize> {
        self.children.iter().take(self.children_len).copied()
    }

    fn add_forgotten(&mut self, (seq, f): (usize, C)) {
        if !self.forgotten.iter_mut().take(self.forgotten_len).any(
            |(forgotten_seq, forgotten_f)| {
                if *forgotten_seq == seq {
                    *forgotten_f = f;
                    true
                } else {
                    false
                }
            },
        ) {
            self.forgotten[self.forgotten_len] = (seq, f);
            self.forgotten_len += 1;
        }
    }

    fn forgotten_values(&self) -> impl Iterator<Item = C> {
        self.forgotten
            .iter()
            .take(self.forgotten_len)
            .map(|(_, value)| *value)
    }

    fn priority(&self) -> Option<C> {
        if self.pending || self.goal {
            return Some(self.f);
        }

        self.forgotten_values()
            // .chain(core::iter::once(self.f))
            .min()
    }
}

impl<const SIZE: usize, const BF: usize, G, H, Goal> Sma<SIZE, BF, (G, Goal), H, G::State, G::Cost>
where
    G: Graph,
    G::State: Eq,
    G::Cost: Cost,
    H: FnMut(&G::State) -> G::Cost,
    Goal: Fn(&G::State) -> bool,
{
    fn search(&mut self, graph: &G, start: G::State, goal: Goal, memory: usize) -> Option<G::Cost> {
        {
            let goal = goal(&start);
            self.make_node(0, start, None, G::Cost::INITIAL, goal);
        }

        self.run(graph, goal, memory)
    }

    fn run(&mut self, graph: &G, goal: Goal, memory: usize) -> Option<G::Cost> {
        while let Some(parent_id) = self.pop_open() {
            let node = self.node(parent_id);
            if node.priority() == Some(Cost::MAX) {
                return None;
            }
            if node.goal {
                return Some(node.g);
            }

            if !self.prune(memory, parent_id) {
                let node = self.node_mut(parent_id);
                node.f = Cost::MAX;
                node.pending = false;
                node.forgotten_len = 0;

                self.backup_node(parent_id);

                continue;
            }

            let node = self.node(parent_id);

            if node.pending {
                self.pending(graph, parent_id, &goal, memory);
            } else {
                self.forgotten(graph, parent_id, &goal, memory);
            }

            self.backup_node(parent_id);
        }

        None
    }

    fn pending(&mut self, graph: &G, parent_id: ID, goal: &Goal, memory: usize) {
        let node = self.node(parent_id);
        let parent_cost = node.g;
        let parent_f = node.f;

        let mut len = 0;
        let mut successors =
            [const { (0, MaybeUninit::<G::State>::uninit(), G::Cost::INITIAL) }; BF];
        let emit = |state: G::State, cost: G::Cost| {
            if len < BF {
                let (i, s, c) = &mut successors[len];
                *i = len;
                s.write(state);
                *c = cost;

                len += 1;
            }
        };

        graph.successors(&node.state, emit);

        for (child_seq, child_state, child_cost) in successors.into_iter().take(len) {
            // SAFETY: just initialized
            let child_state = unsafe { child_state.assume_init() };

            if !self.on_path(parent_id, &child_state) {
                let child_id = {
                    let goal = goal(&child_state);
                    self.make_node(
                        child_seq,
                        child_state,
                        Some(parent_id),
                        parent_cost + child_cost,
                        goal,
                    )
                };

                let node = self.node_mut(child_id);
                if node.goal {
                    node.f = parent_f.max(node.g + node.h);
                } else if node.depth >= memory - 1 {
                    node.f = Cost::MAX;
                } else {
                    node.f = parent_f.max(node.g + node.h);
                }
            }
        }

        let node = self.node_mut(parent_id);

        let goal = node.goal;
        let is_leaf = node.children_len == 0;

        node.pending = false;

        if goal {
            self.push_open(parent_id);
        }
        if !is_leaf {
            self.remove_leaf(parent_id);
        }
    }

    fn forgotten(&mut self, graph: &G, parent_id: ID, goal: &Goal, memory: usize) {
        let (forgotten_seq, _) = self.pop_forgotten(parent_id);

        let node = self.node(parent_id);
        let parent_cost = node.g;
        let parent_f = node.f;

        let mut forgotten = None;
        let mut len = 0;
        let emit = |state: G::State, cost: G::Cost| {
            if len == forgotten_seq {
                forgotten = Some((state, cost));
            }

            len += 1;
        };

        graph.successors(&node.state, emit);

        let (forgotten_state, forgotten_cost) = forgotten.expect("cannot restore forgotten");
        let forgotten_id = {
            let goal = goal(&forgotten_state);
            self.make_node(
                forgotten_seq,
                forgotten_state,
                Some(parent_id),
                parent_cost + forgotten_cost,
                goal,
            )
        };

        let node = self.node_mut(forgotten_id);
        if node.goal {
            node.f = parent_f.max(node.g + node.h);
        } else if node.depth >= memory - 1 {
            node.f = Cost::MAX;
        } else {
            node.f = parent_f.max(node.g + node.h).max(forgotten_cost);
        }

        let node = self.node(parent_id);
        let goal = node.goal;
        let have_forgotten_nodes = node.forgotten_len > 0;

        if have_forgotten_nodes || goal {
            self.push_open(parent_id);
        }
    }
}

/// # Panics
pub fn search<const SIZE: usize, const BF: usize, G, H, Goal>(
    graph: &G,
    start: G::State,
    h: H,
    goal: Goal,
    memory: usize,
) -> Option<G::Cost>
where
    G: Graph,
    G::State: Eq,
    G::Cost: Cost,
    H: FnMut(&G::State) -> G::Cost,
    Goal: Fn(&G::State) -> bool,
{
    assert!(
        SIZE > BF + 1 && memory <= SIZE - BF && memory > 1,
        "invalid request"
    );

    let mut sma = Sma::<SIZE, BF, (G, Goal), H, G::State, G::Cost> {
        _data: marker::PhantomData::<(G, Goal)>,
        h,
        live: 0,
        counter: RangeFrom { start: 0 }.iter(),
        nodes_len: 0,
        nodes: [const { MaybeUninit::uninit() }; SIZE],
        free_len: 0,
        free: [0; SIZE],
        opens_len: 0,
        opens: [0; SIZE],
        leaves_len: 0,
        leaves: [0; SIZE],
    };

    sma.search(graph, start, goal, memory)
}

impl<const SIZE: usize, const BF: usize, G, H, State, Cost> Drop
    for Sma<SIZE, BF, G, H, State, Cost>
{
    fn drop(&mut self) {
        if mem::needs_drop::<Node<BF, State, Cost>>() {
            for node in self.nodes.iter_mut().take(self.nodes_len) {
                // SAFETY: nodes are initialized from 0 to nodes_len
                unsafe {
                    node.assume_init_drop();
                }
            }
        }
    }
}
