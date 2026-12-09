// https://leetcode.com/problems/maximum-capacity-within-budget/
// 3814. Maximum Capacity Within Budget
pub struct Solution;
impl Solution {
    pub fn max_capacity(costs: Vec<i32>, capacity: Vec<i32>, budget: i32) -> i32 {
        let mut cc = costs.into_iter().zip(capacity.into_iter()).collect::<Vec<_>>();
        cc.sort_unstable();
        let mut cap_prefix = vec![0; cc.len()];
        cap_prefix[0] = cc[0].1;
        for i in 1..cc.len() {
            cap_prefix[i] = cap_prefix[i - 1].max(cc[i].1);
        }
        let mut ans = 0;
        let mut r = cc.len();
        for l in 0..cc.len() {
            let (cst, cap) = cc[l];
            if cst >= budget {
                break;
            }
            ans = ans.max(cap);
            let rem = budget - cst;
            while r > 0 && cc[r - 1].0 >= rem {
                r -= 1;
            }
            if l == 0 {
                continue;
            }
            let j = l.min(r);
            if j > 0 {
                ans = ans.max(cap + cap_prefix[j - 1]);
            }
        }
        ans
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn max_capacity() {
        assert_eq!(Solution::max_capacity(vec![4, 8, 5, 3], vec![1, 5, 2, 7], 8), 8);
        assert_eq!(Solution::max_capacity(vec![3, 5, 7, 4], vec![2, 4, 3, 6], 7), 6);
        assert_eq!(Solution::max_capacity(vec![2, 2, 2], vec![3, 5, 4], 5), 9);
    }
}
