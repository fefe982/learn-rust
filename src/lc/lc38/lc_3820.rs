// https://leetcode.com/problems/pythagorean-distance-nodes-in-a-tree/
// 3820. Pythagorean Distance Nodes in a Tree
pub struct Solution;
impl Solution {
    fn dfs(g: &Vec<Vec<usize>>, s: usize) -> Vec<i32> {
        let n = g.len() as i32;
        let mut res = vec![n; g.len()];
        res[s] = 0;
        let mut q = std::collections::VecDeque::from([(s, 0)]);
        while let Some((u, d)) = q.pop_front() {
            for &v in &g[u] {
                if res[v] == n {
                    res[v] = d + 1;
                    q.push_back((v, d + 1));
                }
            }
        }
        res
    }
    pub fn special_nodes(n: i32, edges: Vec<Vec<i32>>, x: i32, y: i32, z: i32) -> i32 {
        let mut g = vec![vec![]; n as usize];
        for e in edges {
            g[e[0] as usize].push(e[1] as usize);
            g[e[1] as usize].push(e[0] as usize);
        }
        let dx = Self::dfs(&g, x as usize);
        let dy = Self::dfs(&g, y as usize);
        let dz = Self::dfs(&g, z as usize);
        let mut res = 0;
        for i in 0..n as usize {
            let min1 = dx[i].min(dy[i]);
            let max1 = dx[i].max(dy[i]);
            let min2 = max1.min(dz[i]);
            let max2 = max1.max(dz[i]);
            if min1 * min1 + min2 * min2 == max2 * max2 {
                res += 1;
            }
        }
        res
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::*;
    #[test]
    fn special_nodes() {
        assert_eq!(Solution::special_nodes(4, vec_vec![[0, 1], [0, 2], [0, 3]], 1, 2, 3), 3);
        assert_eq!(Solution::special_nodes(4, vec_vec![[0, 1], [1, 2], [2, 3]], 0, 3, 2), 0);
        assert_eq!(Solution::special_nodes(4, vec_vec![[0, 1], [1, 2], [1, 3]], 1, 3, 0), 1);
    }
}
