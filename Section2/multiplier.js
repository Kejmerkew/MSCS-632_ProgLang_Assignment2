function make_multiplier(factor) {
    return function multiply(x) {
        return x * factor;          // closure captures "factor"
    };
}

let triple_number = make_multiplier(3);
console.log(triple_number(5));      //Output: 15
console.log(triple_number(10));     //Output: 30