// https://leetcode.com/problems/find-the-smallest-balanced-index/
// 3862. Find the Smallest Balanced Index
pub struct Solution;
impl Solution {
    pub fn smallest_balanced_index(nums: Vec<i32>) -> i32 {
        let mut sum = nums.iter().map(|x| *x as i64).sum::<i64>() - *nums.last().unwrap() as i64;
        let mut prod = 1;
        let mut i = nums.len() - 1;
        while sum > prod && i > 0 {
            if let Some(p) = prod.checked_mul(nums[i] as i64) {
                prod = p;
            } else {
                return -1;
            }
            i -= 1;
            sum -= nums[i] as i64;
        }
        if sum == prod {
            i as i32
        } else {
            -1
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn smallest_balanced_index() {
        assert_eq!(
            Solution::smallest_balanced_index(vec![
                1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000,
                1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000,
                1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000,
                1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000, 1000000000,
                1000000000, 1000000000, 359738368, 1, 536870913, 262144, 131072
            ]),
            -1
        );
        assert_eq!(Solution::smallest_balanced_index(vec![2, 1, 2]), 1);
        assert_eq!(Solution::smallest_balanced_index(vec![2, 8, 2, 2, 5]), 2);
        assert_eq!(Solution::smallest_balanced_index(vec![1]), -1);
    }
}
