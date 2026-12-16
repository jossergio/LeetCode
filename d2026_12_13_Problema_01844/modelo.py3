class Solution:
    def replaceDigits(self, s: str) -> str:
        a = ord ('0')
        resposta = ['a'] * len (s)
        for i, c in enumerate (s):
            if i % 2 == 1:
                resposta [i] = chr (ord (s [i - 1]) + ord (c) - a)
            else:
                resposta [i] = c
        return "".join (resposta)
