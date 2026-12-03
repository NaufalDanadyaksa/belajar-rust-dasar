/*  
 main function adalah titik masuk utama dari program Rust. 
 Fungsi ini akan dipanggil saat program dijalankan. Di dalam fungsi main, 
kita dapat menulis kode yang ingin dijalankan saat program dimulai.

cargo= package manager untuk rust, digunakan untuk mengelola dependensi dan membangun proyek Rust.
distribution file= hasil akhir dari project yang nanti akan dijalankan sebagai aplikasi (production-ready). 
untuk membuat distribution file, kita dapat menggunakan perintah cargo build --release.

dalam rust, satu project hanya bisa menggunakan satu min function. alternatifnya menggunakan unit test
Unit test adalah kode yang dikhusukan untuk melakukan percobaan (untuk belajar)
Cara membuat unit test di rust dengan membuat sebuah function dengan nama apapaun, lalu ditambhakan attribute/annotation #[test] pada function tersebut.
*/
fn main() {
    print!("Hello, world! "); // Fungsi print! digunakan untuk mencetak teks ke layar tanpa menambahkan baris baru di akhir.
    println!("This is a sample Rust program.");// Fungsi println! digunakan untuk mencetak teks ke layar dan menambahkan baris baru di akhir.
    println!("Saya naufal")
}

#[test] // Attribute #[test] menandai bahwa fungsi ini adalah unit test.

/*
untuk menjalanakan unit test function gunakan perintah:
cargo test nama_test_function -- --exact (untuk menjalankan function tertentu saja)
cargo test nama_test_function -- --exact --nocapture (untuk menampilkan output dari function test)
*/
fn hello_test(){
    println!("Hello, test! This is a sample Rust program.");
}


#[test]
/* VARIABLE
variable adalah tempat untuk menyimpan data
untuk membuat variable di rust menggunakan kata kunci let
variable di rust bersifat immutable secara default, artinya nilainya tidak dapat diubah setelah diinisialisasi.
untuk membuat variable mutable, kita dapat menggunakan kata kunci mut sebelum nama variable.

rust adalah bahasa yang static typing:
artinya setiap kita membuat variable dengan jenis tertentu, maka dia tidak akan bisa diubah menjadi jenis lain. misal kita membuat variable dengan jenis string, maka dia tidak bisa diubah menjadi integer. jika ingin mengubahnya, kita harus membuat variable baru dengan jenis yang berbeda.

di rust jika sebuah variable mutable dan variable itu tidak diubah dalam kode maka akan muncul warning "variable does not need to be mutable" di terminal. untuk menghilangkan warning tersebut, kita bisa menghapus kata kunci mut pada variable tersebut.

di rust, kita bisa membuat sebuah variable dengan nama yang sama, maka variable sebelumnya akan tertutup (shadowing)
praktek ini tidak disarankan karena dapat membingungkan, sebaiknya gunakan nama variable yang berbeda untuk setiap variable yang dibuat.
*/

fn variable_test(){
    let name = "Naufal"; // variable name bersifat immutable
    println!("Hello, {}!", name);
    let mut age = 20; // variable age bersifat mutable
    println!("I am {} years old.", age);
    age = 21; // mengubah nilai variable age
    println!("Now I am {} years old.", age);
}

#[test]
/*DATA TYPES
Setiap nilai di rust memiliki tipe data. Secara garis besar rust memiliki dua jenis tipe data, yaitu scalar dan compound.
Scalar adalah tipe data yang merepresentasikan satu nilai tunggal, seperti integer, float, boolean, dan char
Compound adalah tipe data yang merepresentasikan kumpulan nilai, seperti tuple dan array.

Scalar types:
Integer: tipe data bilangan bulat, seperti i32, u32, i64,
Float: tipe data bilangan desimal, seperti f32, f64
Boolean: tipe data yang hanya memiliki dua nilai, yaitu true dan false
Char: tipe data yang merepresentasikan satu karakter, seperti 'a', 'b'

Compound types:
Tuple: tipe data yang merepresentasikan kumpulan beberapa nilai/data dengan tipe data yang berbeda-beda 
Array: tipe data yang merepresentasikan kumpulan beberapa nilai/data dengan tipe data yang harus sama

Saat kita membuat variable, secara default kita tidak perlu menyebutkan tipe data secara explicit, karena rust bisa otomatis mendeteksai tipe data apa yang kita gunanakan
Namun, kita juga bisa menyebutkan tipe data secara explicit dengan menambahkan tanda titik dua (:) setelah nama variable, diikuti dengan tipe data yang diinginkan.
*/
fn data_types_test() {
    let age: i32 = 20; // variable age dengan tipe data integer
    let height= 1.75; // variable height dengan tipe data float

    println!("I am {} years old and {} meters tall.", age, height);
}

#[test]
/* NUMBERS

Integer Types:

Signed integer types:
i8: bilangan bulat 8-bit, rentang nilai dari -128 hingga 127
i16: bilangan bulat 16-bit, rentang nilai dari -32,768 hingga 32,767
i32: bilangan bulat 32-bit, rentang nilai dari -2,147,483,648 hingga 2,147,483,647 (default integer type)
i64: bilangan bulat 64-bit, rentang nilai dari -9,223,372,036,854,775,808 hingga 9,223,372,036,854,775,807
i128: bilangan bulat 128-bit, rentang nilai dari -170,141,183,460,469,231,731,687,303,715,884,105,728 hingga 170,141,183,460,469,231,731,687,303,715,884,105,727

Unsigned integer types:
u8: bilangan bulat 8-bit, rentang nilai dari 0 hingga 255
u16: bilangan bulat 16-bit, rentang nilai dari 0 hingga 65,535
u32: bilangan bulat 32-bit, rentang nilai dari 0 hingga 4,294,967,295
u64: bilangan bulat 64-bit, rentang nilai dari 0 hingga 18,446,744,073,709,551,615 
u128: bilangan bulat 128-bit, rentang nilai dari 0 hingga 340,282,366,920,938,463,463,374,607,431,768,211,455


Float Types:
f32: bilangan desimal 32-bit, presisi hingga 6-7 digit
f64: bilangan desimal 64-bit, presisi hingga 15-16 digit (default float type)


Usize Types:
usize: tipe data number integer yang panjangannya tergantung pada arsitektur sistem (32-bit atau 64-bit). Digunakan untuk mengindeks koleksi dan ukuran memori.
isize (signed size)
usize (unsigned size)


Konversi Tipe Data Number:
Rust bisa melakukan konversi tipe data dari tipe data number yang lebih kecil ke type data number yang lebih besar, atau sebaliknya
Namun perlu diperhatikan, jika kita melakukan konversi dari tipe data number yang lebih besar ke tipe data number yang lebih kecil, maka akan terjadi yang nama Integer Overflow, yaitu nilai yang dihasilkan akan menjadi tidak sesuai dengan yang diharapkan. Misal kita mengkonversi 1000000 dalam bentuk i32 ke i8, maka akan terjadi Integer overvlow, karena i8 tidak bisa menampung nilai tersebut
Untuk melakukan konversi, kita bisa menggunakan kata kunci 'as'
*/ 

fn numbers_test() {
    let a: i32 = 10; // variable a dengan tipe data integer
    let b: f64 = 3.14; // variable b dengan tipe data float
    let c: u8 = 255; // variable c dengan tipe data unsigned integer
    let d: usize = 100; // variable d dengan tipe data usize

    println!("Integer: {}, Float: {}, Unsigned Integer: {}, Usize: {}", a, b, c, d);

    // Konversi tipe data number
    let a: i8 = 10;
    println!("{}", a);

    let b: i16= a as i16; // konversi dari i8 ke i16
    println!("{}", b);

    let c: i32 = b as i32; // konversi dari i16 ke i32
    println!("{}", c);

    let e:i32 = 10000;
    let f: i8 = e as i8; // konversi dari i32 ke i8 (akan terjadi Integer Overflow)
    println!("{}", f);
}


#[test]
/* NUMERIC OPERATIONS 
Rust mendukung semua operasi numerik
Operator yang digunakan hampir sama dengan bahasa pemrograman lain, seperti +, -, *, /, %, dan lain-lain


Augmented Assignment Operators:
Operator augmented assignment adalah operator yang digunakan untuk melakukan operasi pada variable dan menyimpan hasilnya kembali ke variable tersebut.

a += 10 sama dengan a = a + 10 dalam numeric operator
a -= 10 sama dengan a = a - 10 dalam numeric operator
a *= 10 sama dengan a = a * 10 dalam numeric operator
a /= 10 sama dengan a = a / 10 dalam numeric operator
a %= 10 sama dengan a = a % 10 dalam numeric operator
*/

fn numeric_operator() {
    let a= 10;
    let b= 10;
    let c= a + b; // penjumlahan
    let d= a - b; // pengurangan
    let e= a * b; // perkalian
    let f= a / b; // pembagian
    let g= a % b; // modulus
    println!("a + b = {}", c);
    println!("a - b = {}", d);
    println!("a * b = {}", e);
    println!("a / b = {}", f);
    println!("a % b = {}", g);

    // Augmented Assignment Operators
    let mut h = 10;
    h += 10; // sama dengan h = h + 10
    println!("h += 10 = {}", h);
    h -= 10; // sama dengan h = h - 10
    println!("h -= 10 = {}", h);
    h *= 10; // sama dengan h = h * 10
    println!("h *= 10 = {}", h);
    h /= 10; // sama dengan h = h / 10
    println!("h /= 10 = {}", h);
    h %= 10; // sama dengan h = h % 10
    println!("h %= 10 = {}", h);    
}


#[test]
/* BOOLEAN
Tipe data boolean hanya memiliki dua nilai, yaitu true dan false.
*/

fn boolean() {
    let a = true; // variable a dengan tipe data boolean
    let b:bool = false; // variable b dengan tipe data boolean
    println!("a = {}, b = {}", a, b);
}