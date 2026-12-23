// mendefinisikan fungsi, statement, dan expression
fn hitung_luas_persegi_panjang(panjang: u32, lebar: u32) -> u32 {
    panjang * lebar // expression: tanpa titik koma di akhir, mengembalikan nilai
}

fn hitung_panjang(teks: &String) -> usize {
    teks.len() // expression: mengembalikan panjang string hanya meminjam tidak memiliki
}

fn tambah_seru(teks: &mut String) {
    teks.push_str("!"); // expression: menambahkan tanda seru ke string yang dipinjam secara mutable
}

fn main() {
// 1 hello world
// println!("Hello, world!");

// 2 variable immuntable, mutable, dan constant
//     let nama = "Gandi";
//     let mut skor: u32 = 10;
//     skor = 22;

//     const BATAS_MAKSIMAL: u32 = 100;

//     println!("Pemain: {}, Skor: {}/{}", nama, skor, BATAS_MAKSIMAL);

// 3 tipe data majemuk
    // tuple
    let pengguna: (&str, u8, bool) = ("Gandi", 22, true);
    let (nama, umur, aktif) = pengguna; // Destructuring
    println!("Pengguna: {}, Umur: {}, Aktif: {}", nama, umur, aktif);

    // Array dengan panjang tetap 4 elemen
    let nilai_ujian: [i32; 4] = [90, 85, 78, 92];
    println!("Nilai ujian pertama: {}", nilai_ujian[0]);

// 4 statement dan expression
    let luas = hitung_luas_persegi_panjang(10, 5);
    println!("Luas persegi panjang: {} satuan persegi", luas);

// 5 percabangan dengan if dan else
    let suhu = 32;

    if suhu >= 30 {
        println!("Cuaca panas");
    } else if suhu <= 20 {
        println!("Cuaca dingin");
    } else {
        println!("Cuaca sedang");
    }

    // menggunakan if sebagai expression
    let status_ac = if suhu >= 30 { "Hidupkan AC" } else { "Matikan AC" };
    println!("Status AC: {}", status_ac);

// 6 perulangan: loop, while, dan for
    // 1. loop dengan nilai kembalian
    let mut hitungan = 0;
    let hasil = loop {
        hitungan += 1;

        if hitungan == 3 {
            break hitungan * 10; // mengembalikan nilai dari loop
        }
    };
    println!("Hasil dari loop: {}", hasil);

    // 2. while loop
    let mut mundur = 3;
    while mundur > 0 {
        println!("Hitung Mundur: {}", mundur);
        mundur -= 1;
    }

    // 3. for pada rentang inklusif (1 hingga 3)
    for angka in 1..=3 {
        println!("Angka iterasi ke-{}", angka);
    }

// stack dan heap
    // Stack: menyimpan data dengan ukuran tetap, cepat diakses, dan otomatis dibersihkan
    let angka_stack: i32 = 42; // disimpan di stack

    // Heap: menyimpan data dengan ukuran dinamis, lambat diakses, dan perlu dibersihkan secara manual
    let angka_heap: Box<i32> = Box::new(42); // disimpan di heap

    println!("Angka di stack: {}", angka_stack);
    println!("Angka di heap: {}", angka_heap);

// 7 move, clone, dan copy
    let s1 = String::from("Belajar Rust");
    let s2 = s1; // kepemilikan berpindah (move), s1 ke s2

    // println!("{}", s1); // ini akan error karena s1 sudah tidak valid
    println!("{}", s2);

    // jika benar benar butuh salinan penuh di heap, gunakan .clone()
    let s3 = s2.clone();
    println!("Salinan s2: {}, ke s3: {}",s2,  s3);

    // tipe data primitif seperti integer, float, dan boolean bersifat Copy
    let a = 10;
    let b = a;
    println!("a: {}, b: {}", a, b); // keduanya valid karena tipe data Copy

// 8 Referensi dan Borrowing (meminjam nilai)
    let mut kalimat = String::from("Halo Rust");
    let panjang = hitung_panjang(&kalimat); // meminjam kalimat secara immutable
    println!("'{}' memiliki {} byte.", kalimat, panjang);

    tambah_seru(&mut kalimat); // meminjam kalimat secara mutable
    println!("Kalimat diubah: {}", kalimat);

// 9 Slices
    let kalimat = String::from("Bahasa Rust");
    let kata_pertama : &str = &kalimat[0..6];
    let kata_kedua: &str = &kalimat[7..];
    println!(" {} | {}", kata_pertama, kata_kedua);
}