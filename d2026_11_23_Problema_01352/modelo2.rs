struct ProductOfNumbers {
    ultimos: Vec<i32>
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl ProductOfNumbers {

    fn new() -> Self {
        Self { ultimos: vec![1] } // Prefixo; elemento neutro da multiplicação
    }
    
    fn add(&mut self, num: i32) {
        if num == 0 {
            self.ultimos = vec![1];
        } else {
            self.ultimos.push (self.ultimos.last ().unwrap () * num);
        }
    }
    
    fn get_product(&self, k: i32) -> i32 {
        let t = self.ultimos.len () - 1;
        let k = k as usize; // Muda o tipo
        if k > t {
            0
        } else {
            self.ultimos [t] / self.ultimos [t - k]
        }
    }
}

/**
 * Your ProductOfNumbers object will be instantiated and called as such:
 * let obj = ProductOfNumbers::new();
 * obj.add(num);
 * let ret_2: i32 = obj.get_product(k);
 */
 