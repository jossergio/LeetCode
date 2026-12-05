/**
 * @param {string} s
 * @return {string}
 */
var resultingString = function(s) {
    const par = function (a, b) {
        if (a > b) {
            [a, b] = [b, a]; // Facilitar
        }
        return ((a === 'a' && b === 'z') ||
            a.charCodeAt (0) + 1 === b.charCodeAt (0));
    }
    let pilha = new Array ();
    for (let c of s) {
        if (pilha.length !== 0 && par (c, pilha [pilha.length - 1])) {
            pilha.pop ();
        } else {
            pilha.push (c);
        }
    }
    return pilha.join ("");
};
