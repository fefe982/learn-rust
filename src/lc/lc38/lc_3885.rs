// https://leetcode.com/problems/design-event-manager/
// 3885. Design Event Manager
pub struct EventManager {
    q: std::collections::BinaryHeap<(i32, std::cmp::Reverse<i32>)>,
    m: std::collections::HashMap<i32, i32>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl EventManager {
    pub fn new(events: Vec<Vec<i32>>) -> Self {
        let mut q = std::collections::BinaryHeap::new();
        let mut m = std::collections::HashMap::new();
        for e in events {
            q.push((e[1], std::cmp::Reverse(e[0])));
            m.insert(e[0], e[1]);
        }
        Self { q, m }
    }

    pub fn update_priority(&mut self, event_id: i32, new_priority: i32) {
        self.q.push((new_priority, std::cmp::Reverse(event_id)));
        self.m.insert(event_id, new_priority);
    }

    pub fn poll_highest(&mut self) -> i32 {
        while let Some(&(priority, std::cmp::Reverse(event_id))) = self.q.peek() {
            if self.m.get(&event_id).cloned().unwrap_or(-1) != priority {
                self.q.pop();
            } else {
                self.q.pop();
                self.m.remove(&event_id);
                return event_id;
            }
        }
        -1
    }
}

/**
 * Your EventManager object will be instantiated and called as such:
 * let obj = EventManager::new(events);
 * obj.update_priority(eventId, newPriority);
 * let ret_2: i32 = obj.poll_highest();
 */
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn test_event_manager() {
        let null = 0;
        for case in [
            (
                vec![
                    "EventManager",
                    "pollHighest",
                    "updatePriority",
                    "pollHighest",
                    "pollHighest",
                ],
                vec_any![[[[5, 7], [2, 7], [9, 4]]], [], [9, 7], [], []],
                vec![null, 2, null, 5, 9],
            ),
            (
                vec!["EventManager", "pollHighest", "pollHighest", "pollHighest"],
                vec_any![[[[4, 1], [7, 2]]], [], [], []],
                vec![null, 7, 4, -1],
            ),
        ] {
            let mut obj = EventManager::new(case.1[0][0].as_vec_vec_i32());
            for (i, &op) in case.0.iter().enumerate().skip(1) {
                match op {
                    "pollHighest" => assert_eq!(obj.poll_highest(), case.2[i]),
                    "updatePriority" => obj.update_priority(case.1[i][0].as_i32(), case.1[i][1].as_i32()),
                    _ => {}
                }
            }
        }
    }
}
