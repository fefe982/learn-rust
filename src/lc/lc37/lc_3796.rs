// https://leetcode.com/problems/find-maximum-value-in-a-constrained-sequence/
// 3796. Find Maximum Value in a Constrained Sequence
pub struct Solution;
impl Solution {
    pub fn find_max_val(n: i32, restrictions: Vec<Vec<i32>>, diff: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut s = Vec::with_capacity(n);
        s.push(0);
        for i in 1..n {
            s.push(s[i - 1] + diff[i - 1]);
        }
        let mut h = std::collections::BinaryHeap::new();
        for r in restrictions {
            let i = r[0] as usize;
            let m = s[i] + r[1];
            h.push(std::cmp::Reverse((m, i)));
        }
        let mut m = 0;
        let mut c = 0;
        for i in 1..n {
            let nc = c + diff[i - 1];
            let mut r = i32::MAX;
            while let Some(&std::cmp::Reverse((sm, si))) = h.peek() {
                if si < i {
                    h.pop();
                } else {
                    r = sm - s[i];
                    break;
                }
            }
            c = nc.min(r);
            m = m.max(c);
        }
        m
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn find_max_val() {
        assert_eq!(
            Solution::find_max_val(10, vec_vec![[3, 1], [8, 1]], vec![2, 2, 3, 1, 4, 5, 1, 1, 2]),
            6
        );
        assert_eq!(
            Solution::find_max_val(8, vec_vec![[3, 2]], vec![3, 5, 2, 4, 2, 3, 1]),
            12
        );
    }
}
