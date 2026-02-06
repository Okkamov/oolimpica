# Example: Alabama Down Pillow Kicking Federation Championships
# Type: Group, Limited Entry, Local, Time-bounded
#
# Demonstrates a fully custom activity with:
# - Custom sport definition
# - Limited entry (federation members only)
# - GPS-tracked route with embedded equipment trackers
# - Judge-signed scoring via oracle mechanism
# - Entry fees and prize money

activity = Activity(
    sport = Sport("Cross-Country Down Pillow Kicking"),
    name = "Alabama Down Pillow Kicking Federation Championships 2026",
    description = """
        The annual championship of the Alabama Down Pillow Kicking Federation.
        Athletes compete in a cross-country pillow kicking event across a
        designated GPS route. Pillows are equipped with GPS trackers for
        progress monitoring. Scoring combines distance, style, and time.
    """,
    activity_type = ActivityType.GROUP,
    openness = Openness.LIMITED,
    locality = Locality.LOCAL,
    time_constraint = TimeConstraint(
        type = TimeConstraintType.BOUNDED,
        start = "2026-06-15T08:00:00Z",
        end = "2026-06-15T18:00:00Z",
    ),
)

# Membership restriction
activity.membership_rule = MembershipRule(
    community = "alabama-dpk-federation",
    require_active_membership = True,
    min_membership_months = 3,
)

# Geofence and route
activity.geofence = Geofence.from_region("Alabama, US")
activity.map_config = MapConfig(
    base_layer = MapBaseLayer.TERRAIN,
    route_tolerance_meters = 100.0,  # 100m corridor
)
# Route GPX would be uploaded separately and linked to the activity

# Roles
activity.add_role("athlete", min = 10, max = 50)
activity.add_role("judge", min = 3, max = 5, is_oracle = True)
activity.add_role("pillow_tracker", is_oracle = True)  # GPS trackers in pillows
activity.add_role("medical_staff", min = 1)
activity.add_role("event_director", min = 1, max = 1)

# Data sources
activity.add_data_source(DataSource.SMARTPHONE_GPS, role = "athlete")
activity.add_data_source(DataSource.GPS_TRACKER, role = "pillow_tracker")
activity.add_data_source(DataSource.ORACLE, role = "judge")
activity.add_data_source(
    DataSource.EXTERNAL_API,
    config = {"provider": "openweathermap", "type": "current"},
)

# Custom scoring function
def score(participant, events):
    """
    Championship scoring formula:
    Final Score = (pillow_distance × style_average) / elapsed_time

    - pillow_distance: total distance the pillow traveled (from GPS tracker)
    - style_average: average style score from judges (0-10 scale)
    - elapsed_time: participant's total time in seconds
    """
    pillow_events = [e for e in events if e.source_role == "pillow_tracker"]
    judge_events = [e for e in events if e.source_role == "judge"]

    pillow_distance = sum(e.data.get("distance_m", 0) for e in pillow_events)
    style_scores = [e.data.get("style_score", 0) for e in judge_events]
    style_avg = avg(style_scores) if style_scores else 0

    elapsed = participant.elapsed_seconds
    if elapsed <= 0:
        return 0

    return (pillow_distance * style_avg) / elapsed

activity.scoring = ScoringRule(
    function = score,
    parameters = [
        ScoreParameter("pillow_distance", type = "float", unit = "m"),
        ScoreParameter("style_score", type = "float", unit = "points"),
        ScoreParameter("elapsed_time", type = "duration", unit = "seconds"),
        ScoreParameter("final_score", type = "float", unit = "points"),
    ],
    rank_by = "final_score",
    rank_order = RankOrder.DESC,
    tiebreaker = "earliest_finish",
)

# Additional settings
activity.settings.update(
    entry_fee = Money(25, "USD"),
    prize_pool = Money(500, "USD"),
    prize_distribution = {
        1: Money(250, "USD"),
        2: Money(150, "USD"),
        3: Money(100, "USD"),
    },
    min_age = 16,
    max_age = 65,
    equipment = [
        "regulation_down_pillow",
        "helmet",
        "athletic_shoes",
        "numbered_bib",
    ],
    rules_document = "https://alabama-dpk.org/rules/2026",
    waiver_required = True,
    insurance_required = True,
    weather_cancellation_policy = "Wind speed > 40 km/h or thunderstorm warning",
)
