//Пример 3: Макрос, который повторяет блок кода
//Макрос repeat_code выполнит блок кода заданное количество раз.


macro_rules! repeat_code {
    ($count:expr, $code:block) => {
        for _ in 0..$count {
            $code
        }
    };
}

fn main() {
    let mut n = 0;
    repeat_code!(5, {
        n += 1;
        println!("Hello {}", n);
    });
}
