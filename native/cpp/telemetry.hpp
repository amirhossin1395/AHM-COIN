#ifndef AHM_TELEMETRY_HPP
#define AHM_TELEMETRY_HPP
#include <cstddef>
#include <cstdint>
namespace ahm::telemetry {
/* Operational-only latency statistics. Never feeds ledger or consensus decisions. */
class LatencySummary {
public:
    bool observe(std::uint64_t microseconds) noexcept;
    std::size_t count() const noexcept { return count_; }
    std::uint64_t minimum() const noexcept { return minimum_; }
    std::uint64_t maximum() const noexcept { return maximum_; }
    long double mean() const noexcept;
private:
    std::size_t count_{0};
    std::uint64_t minimum_{0};
    std::uint64_t maximum_{0};
    long double total_{0};
};
}
#endif
