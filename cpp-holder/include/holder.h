#ifndef HOLDER_H_
#define HOLDER_H_

extern "C" {

    /// Callback function used to return whatever holder was holding
    typedef void (*CallbackType)(void* data_ptr);

    /// Holds whatever it gets and returns after a while
    /// 
    /// Parameters:
    /// - callback: A function called to return held item to its owner
    /// - data_ptr: Whatever needs to be held
    ///
    /// Note:
    /// - The callback will run in a separate thread.
    /// - Ensure the `data_ptr` is valid and accessible during the execution of the callback.
    /// - The client code is responsible for releasing any resources that `data_ptr` owns, as ownership is not transferred.
    void Hold(CallbackType callback, void* data_ptr);
}

#endif // HOLDER_H_