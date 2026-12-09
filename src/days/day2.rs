use std::cell::RefCell;
use std::rc::Rc;

pub fn _nope(input: &str) -> String {
    //roygbv
    let traverse = "roygbv";
    let goy: Vec<&str> = input.trim().split("").filter(|&a| a != "").collect();
    let mut pointer = 0;
    let mut sum = 0;
    for &i in goy.iter() {
        let pos = traverse.find(&i); // where destination is at
        if let Some(p) = pos {
            let mut s = (p as i32 - pointer);
            if s == 0 {
                s = 6;
            }
            //
            //if s <= 0 {
            //    s = 6 + s.abs(); // wrap around
            //}
            pointer = p as i32;
            sum += s;
            println!("distance traveled{:?}", s);
            println!(" the sum{:?}", sum);

            println!("{:?}", traverse);
            println!("{:?}", traverse.chars().nth(pointer as usize));
            //println!("{:?}{:?}", " ".repeat(pointer as usize), "^");
        }
    }
    return sum.to_string();
}

type Link<T> = Option<Rc<RefCell<Node<T>>>>;

pub struct Node<T> {
    val: T,
    next: Link<T>,
}

impl<T> Node<T> {
    pub fn _val(self) -> T {
        return self.val;
    }
}

pub struct LinkedList<T> {
    head: Link<T>,
    tail: Link<T>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        LinkedList {
            head: None,
            tail: None,
        }
    }
    pub fn push(&mut self, val: T) {
        let n = Rc::new(RefCell::new(Node {
            val: val,
            next: None,
        }));
        match self.tail.take() {
            Some(old_tail) => {
                // old tail points forward, new node points back at head: a circle
                old_tail.borrow_mut().next = Some(n.clone());
                n.borrow_mut().next = self.head.clone();
                self.tail = Some(n);
            }
            None => {
                n.borrow_mut().next = Some(n.clone());
                self.head = Some(n.clone());
                self.tail = Some(n);
            }
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        if let Some(tail) = self.tail.take() {
            tail.borrow_mut().next = None;
        }
    }
}

pub fn part1(input: &str) -> String {
    let goy: Vec<&str> = input.trim().split("").filter(|&a| a != "").collect();
    let mut l: LinkedList<String> = LinkedList::new();
    l.push("r".to_string());
    l.push("o".to_string());
    l.push("y".to_string());
    l.push("g".to_string());
    l.push("b".to_string());
    l.push("v".to_string());

    let mut pointer = l.head.clone();
    let mut sum = 0;
    for i in goy {
        // move first. a match before any step would add 0, but landing on the
        // same letter means one full trip around the circle (6 steps)
        loop {
            let next = {
                let node = pointer.as_ref().unwrap().borrow();
                node.next.clone()
            };
            sum += 1;
            pointer = next;
            if pointer.as_ref().unwrap().borrow().val == i {
                break;
            }
        }
    }

    //return String::new();
    return sum.to_string();
}

pub fn part2(input: &str) -> String {
    // every step that doesn't move forward costs a lap (6), so do the r's first
    // while still on r, then walk the rest backwards: v b g y o
    let order = vec!["r", "v", "b", "g", "y", "o"];
    let mut goy: Vec<&str> = input.trim().split("").filter(|&a| a != "").collect();
    goy.sort_by_key(| item | {
        order
            .iter()
            .position(|x| x == item)
            .unwrap_or(usize::MAX)
    });
    println!("{:?}", goy);
    let g: &str = &goy.join("");
    return self::part1(g);
}
