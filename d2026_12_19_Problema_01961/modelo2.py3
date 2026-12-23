class Solution:
    def isPrefixString(self, s: str, words: list[str]) -> bool:
        tmp = ""
        for w in words:
            tmp += w
            if len (tmp) >= len (s):
                break # Não gosto de usar, mas aqui simplifica
        return tmp == s
