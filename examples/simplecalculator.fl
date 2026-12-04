fn calculate(a, op, b) {
    if op == "+" { return a + b; }
    if op == "-" { return a - b; }
    if op == "*" { return a * b; }
    if op == "/" {
        if b == 0 {
            println("Error: division by zero");
            return 0;
        }
        return a / b;
    }
    println("Unknown operator: " + op);
    return 0;
}
 
println(to_string(calculate(10, "+", 5)));
println(to_string(calculate(10, "-", 3)));
println(to_string(calculate(10, "*", 4)));
println(to_string(calculate(10, "/", 2)));
