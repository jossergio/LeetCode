/**
 * @param {string} s
 * @return {number}
 */
var firstMatchingIndex = function(s) {
    let i = 0;
    let j = s.length - 1;
    while (i <= j){
        if (s [i] === s [j]){
            return i;
        }
        i += 1;
        j -= 1;
    }
    return -1;
};
