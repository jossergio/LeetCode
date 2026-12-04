/**
 * @param {string} s
 * @return {number}
 */
var firstMatchingIndex = function(s) {
    const m = Math.floor (s.length / 2) + (s.length % 2); // Adiciona o do meio, se ímpar
    const t = s.length - 1;
    for (let i = 0; i < m; i += 1) {
        if (s [i] === s [t - i]) {
            return i;
        }
    }
    return -1;
};
