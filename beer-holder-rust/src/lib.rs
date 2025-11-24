pub trait Drinkable {
    fn drink(&self);
}

unsafe extern "C" fn drink(data_ptr: *mut ::std::os::raw::c_void) {
    assert!(!data_ptr.is_null());
    let boxed_trait_object: Box<Box<dyn Drinkable>> =
        Box::from_raw(data_ptr as *mut Box<dyn Drinkable>);
    boxed_trait_object.drink();
}

pub fn hold_and_drink_good(beer: Box<dyn Drinkable>) {
    // Need to put in another Box to make it normal pointer
    let boxed_trait_object: Box<Box<dyn Drinkable>> = Box::new(beer);

    // Convert box to raw
    let beer_ptr = Box::into_raw(boxed_trait_object);

    // Convert raw to C style pointer
    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;

    unsafe {
        holder_sys::Hold(Some(drink), c_ptr);
    }
}

pub fn hold_and_drink_bad(beer: Box<dyn Drinkable>) {
    // Convert box to raw
    let beer_ptr = Box::into_raw(beer);

    // This is not good :( - raw representation is more than just a ptr,
    // yet we are allowed to do so
    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;

    unsafe {
        holder_sys::Hold(Some(drink), c_ptr);
    }
}
