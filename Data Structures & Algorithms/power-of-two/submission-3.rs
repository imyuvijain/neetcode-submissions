impl Solution {
    pub fn is_power_of_two(n: i32) -> bool {
        
        if n<=0 {return false;}

        let mut count = 0;
        let mut number = n;

        for _ in 0..32 {
            count += number & 1;
            number = number >> 1;
        }

        return count==1;

    }
}
