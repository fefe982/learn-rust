// https://leetcode.com/problems/design-auction-system/
// 3815. Design Auction System
pub struct AuctionSystem {
    bid: std::collections::HashMap<(i32, i32), i32>,
    high: std::collections::HashMap<i32, std::collections::BinaryHeap<(i32, i32)>>,
}

/**
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl AuctionSystem {
    pub fn new() -> Self {
        Self {
            bid: std::collections::HashMap::new(),
            high: std::collections::HashMap::new(),
        }
    }

    pub fn add_bid(&mut self, user_id: i32, item_id: i32, bid_amount: i32) {
        self.bid.insert((user_id, item_id), bid_amount);
        self.high
            .entry(item_id)
            .or_insert_with(std::collections::BinaryHeap::new)
            .push((bid_amount, user_id));
    }

    pub fn update_bid(&mut self, user_id: i32, item_id: i32, new_amount: i32) {
        self.add_bid(user_id, item_id, new_amount);
    }

    pub fn remove_bid(&mut self, user_id: i32, item_id: i32) {
        self.bid.remove(&(user_id, item_id));
    }

    pub fn get_highest_bidder(&mut self, item_id: i32) -> i32 {
        if let Some(heap) = self.high.get_mut(&item_id) {
            while let Some(&(bid_amount, user_id)) = heap.peek() {
                if let Some(&actual_bid) = self.bid.get(&(user_id, item_id)) {
                    if actual_bid == bid_amount {
                        return user_id;
                    }
                }
                heap.pop();
            }
        }
        -1
    }
}

/**
 * Your AuctionSystem object will be instantiated and called as such:
 * let obj = AuctionSystem::new();
 * obj.add_bid(userId, itemId, bidAmount);
 * obj.update_bid(userId, itemId, newAmount);
 * obj.remove_bid(userId, itemId);
 * let ret_4: i32 = obj.get_highest_bidder(itemId);
 */
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_3815() {
        //         ["AuctionSystem", "addBid", "addBid", "getHighestBidder", "updateBid", "getHighestBidder", "removeBid", "getHighestBidder", "getHighestBidder"]
        // [[], [1, 7, 5], [2, 7, 6], [7], [1, 7, 8], [7], [2, 7], [7], [3]]

        // Output:
        // [null, null, null, 2, null, 1, null, 1, -1]

        // Explanation
        // AuctionSystem auctionSystem = new AuctionSystem(); // Initialize the Auction system
        // auctionSystem.addBid(1, 7, 5); // User 1 bids 5 on item 7
        // auctionSystem.addBid(2, 7, 6); // User 2 bids 6 on item 7
        // auctionSystem.getHighestBidder(7); // return 2 as User 2 has the highest bid
        // auctionSystem.updateBid(1, 7, 8); // User 1 updates bid to 8 on item 7
        // auctionSystem.getHighestBidder(7); // return 1 as User 1 now has the highest bid
        // auctionSystem.removeBid(2, 7); // Remove User 2's bid on item 7
        // auctionSystem.getHighestBidder(7); // return 1 as User 1 is the current highest bidder
        // auctionSystem.getHighestBidder(3); // return -1 as no bids exist for item 3
        let mut auction_system = AuctionSystem::new();
        auction_system.add_bid(1, 7, 5);
        auction_system.add_bid(2, 7, 6);
        assert_eq!(auction_system.get_highest_bidder(7), 2);
        auction_system.update_bid(1, 7, 8);
        assert_eq!(auction_system.get_highest_bidder(7), 1);
        auction_system.remove_bid(2, 7);
        assert_eq!(auction_system.get_highest_bidder(7), 1);
        assert_eq!(auction_system.get_highest_bidder(3), -1);
    }
}
