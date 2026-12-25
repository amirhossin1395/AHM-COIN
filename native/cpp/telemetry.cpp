#include "telemetry.hpp"
#include <limits>
namespace ahm::telemetry {
bool LatencySummary::observe(std::uint64_t value) noexcept {
    if (count_ == std::numeric_limits<std::size_t>::max()) return false;
    if (count_ == 0) minimum_ = maximum_ = value;
    else {
        if (value < minimum_) minimum_ = value;
        if (value > maximum_) maximum_ = value;
    }
    ++count_;
    total_ += static_cast<long double>(value);
    return true;
}
long double LatencySummary::mean() const noexcept {
    return count_ == 0 ? 0.0L : total_ / static_cast<long double>(count_);
}
}
