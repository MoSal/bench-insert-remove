use heapless::Vec as HVec;

use criterion::{criterion_group, criterion_main, Criterion};

use std::array;
use std::{iter, mem, sync::LazyLock};
use std::cmp::Ordering;

trait RemoveInsertWithRotates<T> {
    fn remove_insert_rotate(&mut self, remove_index: usize, insert_index: usize, element: T) -> T;
}

impl<T, A> RemoveInsertWithRotates<T> for A where A: AsMut<[T]> {
    fn remove_insert_rotate(&mut self, remove_index: usize, insert_index: usize, element: T) -> T {
        let slice_mut = self.as_mut();
        let length = slice_mut.len();

        assert!(remove_index < length);
        assert!(insert_index < length);

        match remove_index.cmp(&insert_index) {
            Ordering::Equal => (),
            Ordering::Less => slice_mut[remove_index..=insert_index].rotate_left(1),
            Ordering::Greater => slice_mut[insert_index..=remove_index].rotate_right(1),
        }

        mem::replace(&mut slice_mut[insert_index], element)
    }
}

static BUF: LazyLock<Vec<u8>> = LazyLock::new(|| {
    iter::repeat_with(|| fastrand::u8(..))
        .take(1024*1024)
        .collect()
});

fn indexed_u8_arr() -> [u8; 256] {
    array::from_fn(|i| i as u8)
}

fn mtf<F>(original: &[u8], mover: F) where F: Fn(&mut HVec<u8, 256>, usize, usize, u8) -> u8 {
    let indexed = indexed_u8_arr();
    let mut alphabet = HVec::<u8, 256>::from_array(indexed);

    // encode
    let mut mtf = Vec::with_capacity(original.len());

    for &b in original {
        if let Some(pos) = memchr::memchr(b, &alphabet) {
            let pos = u8::try_from(pos).expect("<= u8::MAX");
            let _ = mover(&mut alphabet, pos.into(), 0, b);
            mtf.push(pos);
        }
    }

    assert_eq!(mtf.len(), original.len());

    // decode
    alphabet = HVec::<u8, 256>::from_array(indexed);
    let mut decoded = Vec::with_capacity(mtf.len());

    for &idx in &mtf {
        let b = alphabet[usize::from(idx)];
        let _ = mover(&mut alphabet, idx.into(), 0, b);
        decoded.push(b);
    }

    assert_eq!(original, decoded);
}

fn criterion_benchmark(c: &mut Criterion) {
    let buf = &**BUF;
    c.bench_function("remove_insert_rotate u8", |b| b.iter(|| {
        mtf(buf, |alphabet, remove_index, insert_index, elelement| {
            alphabet.remove_insert_rotate(remove_index, insert_index, elelement)
        })
    }));

    c.bench_function("remove and insert u8", |b| b.iter(|| {
        mtf(buf, |alphabet, remove_index, insert_index, elelement| {
            let ret = alphabet.remove(remove_index);
            alphabet.insert(insert_index, elelement).unwrap();
            ret
        })
    }));

    c.bench_function("remove_insert_unsafe u8", |b| b.iter(|| {
        mtf(buf, |alphabet, remove_index, insert_index, elelement| {
            alphabet.remove_insert(remove_index, insert_index, elelement)
        })
    }));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
