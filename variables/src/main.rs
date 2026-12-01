fn main() {
    //by default, variables are immutable(cant be modified after assigning value)
    let x=5;
    println!("The value of x is: {}", x);
    // x=6;
    println!("The value of x is: {}", x);

    //CONSTANTS
    //1. cant add mut to constants
    //2. must annotate the type of constant(not always reqd for variables)
    //3. can be declared in any scope including global scope
    const PI: f64 = 3.14;
    println!("The value of PI is: {}", PI);
    //4. cant be assigned result of const as variables determined at compile time
    // const MAX_POINTS: u32 = 100_000+x;
    // println!("The value of MAX_POINTS is: {}", MAX_POINTS);


    //SHADOWING
    //1. can declare a new variable with the same name as previous variable
    //2. different that mut, shadowing allows us to change the type of variable
    //3. shadowing is useful when we want to transform a value but still keep the original value(immutable)
    let u= 5;
    println!("The value of u is: {}", u);
    let u = u+20;

    {
        let u = u*2;
        println!("///The value of u in inner scope is: {}", u);
    }
    println!("The value of u is: {}", u);

}
