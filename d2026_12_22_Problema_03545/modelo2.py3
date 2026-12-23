class Solution:
    def minDeletion(self, s: str, k: int) -> int:
        tmp = sorted (Counter (s).values ())
        return len (s) - sum (tmp [max (0, len (tmp) - k):])
        