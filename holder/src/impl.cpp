#include "holder.h"
#include <iostream>
#include <cstdint>
#include <chrono>
#include <thread>
#include <cassert>
#include <vector>


// Just a stupid class to make sure threads do execute before program terminates
class ThreadHandler {

public:
    ThreadHandler() = default;

    void AddThread(std::thread&& thread) {
        m_threads.emplace_back(std::move(thread));
    }

    ~ThreadHandler() {
        for(auto& thread : m_threads) {
            std::cout << "Wait for threads to finish" << std::endl;
            thread.join();
        }
    }

private:
    std::vector<std::thread> m_threads;
};


static ThreadHandler thread_handler;

void Hold(CallbackType callback, void* data_ptr) {

    assert(callback);
    std::cout << "Starting callback thread." << *((uint32_t*)data_ptr) << std::endl;

    thread_handler.AddThread(std::move(std::thread([callback, data_ptr]() {
        std::cout << "Wait..." << std::endl;
        std::this_thread::sleep_for(std::chrono::seconds(3));
        std::cout << "Call callback" << std::endl;
        callback(data_ptr);
    })));
}
