#include "telemetry.hpp"
#include <cassert>
#include <cmath>
int main() {
    ahm::telemetry::LatencySummary s;
    assert(s.count() == 0 && s.mean() == 0.0L);
    assert(s.observe(100));
    assert(s.observe(300));
    assert(s.observe(200));
    assert(s.count() == 3);
    assert(s.minimum() == 100);
    assert(s.maximum() == 300);
    assert(std::fabs(s.mean() - 200.0L) < 0.0001L);
    return 0;
}
