// https://leetcode.com/problems/minimum-k-to-reduce-array-within-limit/
// 3824. Minimum K to Reduce Array Within Limit
pub struct Solution;
impl Solution {
    pub fn minimum_k(nums: Vec<i32>) -> i32 {
        if nums.len() == 1 && nums[0] == 1 {
            return 1;
        }
        let mut low = 1;
        let mut high = nums
            .iter()
            .max()
            .cloned()
            .unwrap()
            .max(((nums.len() as f64).sqrt() as i32) + 1);
        let check = |k: i32| {
            let sum = nums.iter().map(|&x| ((x + k - 1) / k) as i64).sum::<i64>();
            sum <= k as i64 * k as i64
        };
        while low + 1 < high {
            let mid = (low + high) / 2;
            if check(mid) {
                high = mid;
            } else {
                low = mid;
            }
        }
        high
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn minimum_k() {
        assert_eq!(Solution::minimum_k(vec![3, 7, 5]), 3);
        assert_eq!(Solution::minimum_k(vec![1]), 1);
    }
}
