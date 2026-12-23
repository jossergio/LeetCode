class Solution:
    def minDeletion(self, s: str, k: int) -> int:
        contagem = Counter (s)
        resposta = 0
        while len (contagem) > k:
            c = min (contagem.values ())
            for i, v in contagem.items ():
                if v == c:
                    contagem.pop (i)
                    resposta += v
                    break # Não gosto de usar, mas simplifica, aqui
        return resposta
