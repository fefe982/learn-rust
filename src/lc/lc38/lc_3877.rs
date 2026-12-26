// https://leetcode.com/problems/minimum-removals-to-achieve-target-xor/
// 3877. Minimum Removals to Achieve Target XOR
pub struct Solution;
impl Solution {
    pub fn min_removals(nums: Vec<i32>, target: i32) -> i32 {
        let mut m = std::collections::HashMap::new();
        m.insert(0, 0);
        let nn = nums.len() as i32;
        for n in nums {
            let nm = m.clone();
            for (k, v) in nm {
                let e = m.entry(k ^ n).or_insert(0);
                *e = (*e).max(v + 1);
            }
        }
        m.get(&target).cloned().map(|x| nn - x).unwrap_or(-1)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_removals() {
        assert_eq!(Solution::min_removals(vec![1, 2, 3], 2), 1);
        assert_eq!(Solution::min_removals(vec![2, 4], 1), -1);
    }
}
