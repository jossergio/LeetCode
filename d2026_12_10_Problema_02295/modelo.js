/**
 * @param {number[]} nums
 * @param {number[][]} operations
 * @return {number[]}
 */
var arrayChange = function(nums, operations) {
    let mapa = new Map (nums.map ((v, i) => [v, i])); // Em JavaScript, o valor é passado primeiro e o índice depois
    for (let op of operations) {
        let idx = mapa.get (op [0]);
        nums [idx] = op [1];
        mapa.delete (op [0]); // Só para não expandir muito, em um teste grande
        mapa.set (op [1], idx);
    }
    return nums;
};
