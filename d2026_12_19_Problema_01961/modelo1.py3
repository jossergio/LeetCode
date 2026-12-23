class Solution:
    def isPrefixString(self, s: str, words: list[str]) -> bool:
        a = [c for c in s]
        t = len (a)
        i = 0
        q = len (words)
        tmp = []
        while len (tmp) < t and i < q:
            tmp.extend ([c for c in words [i]])
            i += 1
        return len (tmp) == t and \
            all (b == c for b, c in zip (tmp, a))