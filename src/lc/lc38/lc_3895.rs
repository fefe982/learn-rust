// https://leetcode.com/problems/count-digit-appearances/
// 3895. Count Digit Appearances
pub struct Solution;
impl Solution {
    pub fn count_digit_occurrences(nums: Vec<i32>, digit: i32) -> i32 {
        let mut ans = 0;
        for mut n in nums {
            while n > 0 {
                if n % 10 == digit {
                    ans += 1;
                }
                n /= 10;
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn count_digit_occurrences() {
        assert_eq!(Solution::count_digit_occurrences(vec![12, 54, 32, 22], 2), 4);
        assert_eq!(Solution::count_digit_occurrences(vec![1, 34, 7], 9), 0);
    }
}
