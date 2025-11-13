
trait Drinkable {
    fn drink(&self);
}


pub struct Beer {
    name: String,
    abv: f32,
}

impl Beer {
    pub fn new(name: &str, abv: f32) -> Self {
        println!("{} was created", name);
        Self {
            name: name.to_string(),
            abv
        }
    }
}

impl Drinkable for Beer {
    fn drink(&self) {
        println!("You drink {} ({}%)", self.name, self.abv);
    }
}

impl Drop for Beer {
    fn drop(&mut self) {
        println!("{} was destroyed", self.name);
    }
}

pub fn hold_ptr_beer() {
    println!("callback_ptr");

    unsafe extern "C" fn callback_function(data_ptr: *mut ::std::os::raw::c_void) {
        assert!(!data_ptr.is_null());
        let beer_ref = Box::from_raw(data_ptr as *mut Beer);
        beer_ref.drink();
    }

    let beer = Box::new(Beer::new("Pointer beer", 0.5));
    let beer_ptr = Box::into_raw(beer);
    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;

    unsafe {
        cpp_holder_sys::Hold(
            Some(callback_function), // Use Some() around the function pointer
            c_ptr
        );
    }
}

pub fn hold_fat_ptr_beer() {
    println!("callback_ptr");

    unsafe extern "C" fn callback_function(data_ptr: *mut ::std::os::raw::c_void) {
        assert!(!data_ptr.is_null());
        let boxed_trait_object: Box<Box<dyn Drinkable>> = Box::from_raw(data_ptr as *mut Box<dyn Drinkable>);
        boxed_trait_object.drink();
    }

    // Struct on the heap
    let beer: Box<Beer> = Box::new(Beer::new("Trait object beer", 1.5));

    // Struct ptr to trait obj
    let trait_object: Box<dyn Drinkable> = beer;

    // Need to put in another Box here...
    let boxed_trait_object: Box<Box<dyn Drinkable>> = Box::new(trait_object);

    // And box to raw
    let beer_ptr = Box::into_raw(boxed_trait_object);

    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;

    unsafe {
        cpp_holder_sys::Hold(
            Some(callback_function),
            c_ptr
        );
    }
}

pub fn hold_fat_ptr_beer_bad() {
    println!("callback_ptr");
    unsafe extern "C" fn callback_function(data_ptr: *mut ::std::os::raw::c_void) {
        assert!(!data_ptr.is_null());
        let drinkable: Box<Box<dyn Drinkable>> = Box::from_raw(data_ptr as *mut Box<dyn Drinkable>);
        drinkable.drink();
    }

    // Struct on heap
    let beer: Box<Beer> = Box::new(Beer::new("Bad trait obj beer", 1.5));

    // Struct ptr to trait obj
    let trait_object: Box<dyn Drinkable> = beer;

    // Trait obj to raw
    let beer_ptr = Box::into_raw(trait_object);

    // This is not good :( - raw representation is not just ptr
    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;

    unsafe {
        cpp_holder_sys::Hold(
            Some(callback_function),
            c_ptr,
        );
    }
}


pub fn crash_test() {
    println!("callback_ptr");

    // Struct on heap
    let beer: Box<Beer> = Box::new(Beer::new("Gonies", 1.5));

    // Struct ptr to trait obj
    let trait_object: Box<dyn Drinkable> = beer;
    println!("Size of trait_object: {}", std::mem::size_of_val(&trait_object));

    trait_object.drink();

    // Trait obj to raw
    let beer_ptr = Box::into_raw(trait_object);
    println!("Size of beer_ptr: {}", std::mem::size_of_val(&beer_ptr));

    // This is not good :( - we loose object ptr
    let c_ptr = beer_ptr as *mut ::std::os::raw::c_void;
    println!("Size of c_ptr: {}", std::mem::size_of_val(&c_ptr));

    
    // Casting back
    let beer_ptr_2 = unsafe{ Box::from_raw(c_ptr as *mut Box<dyn Drinkable>) };
    println!("Size of beer_ptr_2: {}", std::mem::size_of_val(&beer_ptr_2));

    // And this will crash
    beer_ptr_2.drink();
}