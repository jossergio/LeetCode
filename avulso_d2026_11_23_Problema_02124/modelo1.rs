impl Solution {
    pub fn check_string(s: String) -> bool {
        let s = s.as_bytes ();
        let a = s
            .iter ()
            .enumerate ()
            .rev () // Tem que pegar o último que aparece
            .find_map ( | (i, c) | if *c == b'a' { Some (i) } else { None }); // Option<i>
        let b = s
            .iter ()
            .enumerate ()
            .find_map ( | (i, c) | if *c == b'b' { Some (i) } else { None }); // Idem
        if let Some (a_) = a && let Some (b_) = b {
            a_ < b_ // Só compara os 
        } else {
            true
        }
    }
}
