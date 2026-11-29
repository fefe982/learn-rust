// https://leetcode.com/problems/maximum-sum-of-three-numbers-divisible-by-three/
// 3780. Maximum Sum of Three Numbers Divisible by Three
pub struct Solution;
impl Solution {
    pub fn maximum_sum(nums: Vec<i32>) -> i32 {
        let mut v = vec![vec![0; 3]; 3];
        for n in nums {
            let i = (n % 3) as usize;
            if n > v[i][2] {
                if n > v[i][1] {
                    v[i][2] = v[i][1];
                    if n > v[i][0] {
                        v[i][1] = v[i][0];
                        v[i][0] = n;
                    } else {
                        v[i][1] = n;
                    }
                } else {
                    v[i][2] = n;
                }
            }
        }
        let mut ans = 0;
        for i in 0..3 {
            if v[i][2] != 0 {
                ans = ans.max(v[i][0] + v[i][1] + v[i][2]);
            }
        }
        if v[0][0] != 0 && v[1][0] != 0 && v[2][0] != 0 {
            ans = ans.max(v[0][0] + v[1][0] + v[2][0]);
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn maximum_sum() {
        assert_eq!(Solution::maximum_sum(vec![4, 2, 3, 1]), 9);
        assert_eq!(Solution::maximum_sum(vec![2, 1, 5]), 0);
    }
}
