impl Solution {
    pub fn check_string(s: String) -> bool {
        let s = s.as_bytes ();
        match s
            .iter ()
            .enumerate ()
            .rev () // Tem que pegar o último que aparece
            .find_map ( | (i, c) | if *c == b'a' { Some (i) } else { None }) { // Option<i>
                None => true,
                Some (a_) => match s
                    .iter ()
                    .enumerate ()
                    .find_map ( | (i, c) | if *c == b'b' { Some (i) } else { None }) { // Idem
                        None => true,
                        Some (b_) => a_ < b_
                    }
            }
    }
}
