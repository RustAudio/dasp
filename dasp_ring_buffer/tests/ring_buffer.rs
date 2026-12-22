use dasp_ring_buffer as ring_buffer;

#[test]
fn test_bounded_boxed_slice() {
    let mut rb = ring_buffer::Bounded::from(vec![0; 3].into_boxed_slice());
    assert_eq!(rb.push(1), None);
    assert_eq!(rb.push(2), None);
    assert_eq!(rb.push(3), None);
    assert_eq!(rb.push(4), Some(1));
}

#[test]
fn test_bounded_array() {
    let mut rb = ring_buffer::Bounded::from([0i32; 3]);
    assert_eq!(rb.push(1), None);
    assert_eq!(rb.push(2), None);
    assert_eq!(rb.push(3), None);
    assert_eq!(rb.push(4), Some(1));
}

#[test]
#[should_panic]
fn text_bounded_from_empty_vec() {
    ring_buffer::Bounded::from(Vec::<i32>::new());
}

#[test]
fn test_bounded_from_vec() {
    let mut rb = ring_buffer::Bounded::from(vec![1, 2, 3]);
    assert_eq!(rb.push(4), None);
    assert_eq!(rb.push(5), None);
    assert_eq!(rb.push(6), None);
    assert_eq!(rb.push(7), Some(4));
}

#[test]
#[should_panic]
fn test_bounded_get_out_of_range() {
    let rb = ring_buffer::Bounded::from([0i32; 3]);
    let _ = rb[0];
}

#[test]
fn test_bounded_get_after_wrap_and_pop() {
    let mut rb = ring_buffer::Bounded::from_full([10, 20, 30, 40]);
    assert_eq!(rb.push(50), Some(10));
    let logical: Vec<i32> = rb.iter().copied().collect();
    assert_eq!(logical, vec![20, 30, 40, 50]);
    for (i, expected) in logical.iter().enumerate() {
        assert_eq!(rb.get(i), Some(expected));
        assert_eq!(rb.get_mut(i).copied(), Some(*expected));
    }
    assert_eq!(rb.get(4), None);
    assert_eq!(rb.get_mut(4), None);

    *rb.get_mut(0).unwrap() = 200;
    assert_eq!(
        rb.iter().copied().collect::<Vec<_>>(),
        vec![200, 30, 40, 50]
    );

    let mut rb2 = ring_buffer::Bounded::from_full([10, 20, 30, 40]);
    assert_eq!(rb2.pop(), Some(10));
    let logical2: Vec<i32> = rb2.iter().copied().collect();
    assert_eq!(logical2, vec![20, 30, 40]);
    for (i, expected) in logical2.iter().enumerate() {
        assert_eq!(rb2.get(i), Some(expected));
    }
    assert_eq!(rb2.get(3), None);
}
