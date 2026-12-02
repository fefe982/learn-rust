// https://leetcode.com/problems/minimum-subarray-length-with-distinct-sum-at-least-k/
// 3795. Minimum Subarray Length With Distinct Sum At Least K
pub struct Solution;
impl Solution {
    pub fn min_length(nums: Vec<i32>, k: i32) -> i32 {
        let mut p = std::collections::HashMap::new();
        let mut i = 0;
        let mut l = usize::MAX;
        let mut s = 0;
        for j in 0..nums.len() {
            if p.insert(nums[j], j).is_none() {
                s += nums[j];
            }
            while s >= k {
                l = l.min(j - i + 1);
                if p.get(&nums[i]).unwrap() == &i {
                    p.remove(&nums[i]);
                    s -= nums[i];
                }
                i += 1;
            }
        }
        if l == usize::MAX {
            -1
        } else {
            l as i32
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn min_length() {
        assert_eq!(Solution::min_length(vec![2, 2, 3, 1], 4), 2);
        assert_eq!(Solution::min_length(vec![3, 2, 3, 4], 5), 2);
        assert_eq!(Solution::min_length(vec![5, 5, 4], 5), 1);
    }
}
