// https://leetcode.com/problems/sort-array-using-prefix-reversals-ii/
// 4137. Sort Array Using Prefix Reversals II
pub struct Solution;
impl Solution {
    pub fn sort_array(nums: Vec<i32>, pre: Vec<i32>, cost: Vec<i32>) -> i32 {
        use std::cmp::Reverse;
        use std::collections::{BinaryHeap, HashMap};

        let target: Vec<i32> = (0..nums.len() as i32).collect();
        let mut distances = HashMap::from([(nums.clone(), 0_i64)]);
        let mut queue = BinaryHeap::from([Reverse((0_i64, nums))]);

        while let Some(Reverse((distance, state))) = queue.pop() {
            if distances.get(&state) != Some(&distance) {
                continue;
            }
            if state == target {
                return distance as i32;
            }

            for (&prefix, &operation_cost) in pre.iter().zip(&cost) {
                let mut next = state.clone();
                next[..prefix as usize].reverse();
                let next_distance = distance + operation_cost as i64;
                if distances.get(&next).map_or(true, |&best| next_distance < best) {
                    distances.insert(next.clone(), next_distance);
                    queue.push(Reverse((next_distance, next)));
                }
            }
        }

        -1
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sort_array_using_prefix_reversals_ii() {
        assert_eq!(Solution::sort_array(vec![3, 2, 0, 1], vec![2, 3, 4], vec![2, 3, 7]), 9);
        assert_eq!(Solution::sort_array(vec![2, 1, 0], vec![2, 1], vec![5, 8]), -1);
        assert_eq!(Solution::sort_array(vec![0, 1, 3, 2], vec![2, 3, 4], vec![1, 1, 9]), 12);
    }
}
