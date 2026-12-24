// https://leetcode.com/problems/minimum-bitwise-or-from-grid/
// 3858. Minimum Bitwise OR From Grid
pub struct Solution;
impl Solution {
    pub fn minimum_or(grid: Vec<Vec<i32>>) -> i32 {
        let mut or = 0;
        let mut nor = 0;
        for i in (0..=31).rev() {
            let mut flag = true;
            for j in 0..grid.len() {
                let mut exist = false;
                for k in 0..grid[0].len() {
                    if grid[j][k] & nor == 0 && (grid[j][k] & (1 << i)) == 0 {
                        exist = true;
                        break;
                    }
                }
                if !exist {
                    flag = false;
                    break;
                }
            }
            if flag {
                nor |= 1 << i;
            } else {
                or |= 1 << i;
            }
        }
        or
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn minimum_or() {
        assert_eq!(Solution::minimum_or(vec_vec![[1, 5], [2, 4]]), 3);
        assert_eq!(Solution::minimum_or(vec_vec![[3, 5], [6, 4]]), 5);
        assert_eq!(Solution::minimum_or(vec_vec![[7, 9, 8]]), 7);
    }
}
