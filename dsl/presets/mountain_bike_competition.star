# Preset: Mountain Bike Competition
# Type: Group, Open, Local
#
# A local mountain biking race with a predefined route.
# Participants follow a GPS route and are scored by completion time.

activity = Activity(
    sport = Sport("Mountain Biking"),
    name = "Mountain Bike Competition",
    description = "A local mountain bike race. Follow the route and compete for the fastest time.",
    activity_type = ActivityType.GROUP,
    openness = Openness.OPEN,
    locality = Locality.LOCAL,
    time_constraint = TimeConstraint(
        type = TimeConstraintType.BOUNDED,
        # Start and end times are set when the activity is instantiated
    ),
)

activity.add_role("athlete", min = 2, max = 200)
activity.add_role("marshal", min = 1, max = 10)
activity.add_role("judge", min = 1, max = 3, is_oracle = True)

activity.add_data_source(DataSource.SMARTPHONE_GPS, role = "athlete")
activity.add_data_source(DataSource.ORACLE, role = "judge")

activity.scoring = ScoringRule(
    parameters = [
        ScoreParameter("elapsed_time", type = "duration", unit = "seconds"),
        ScoreParameter("distance_km", type = "float", unit = "km"),
        ScoreParameter("checkpoints_hit", type = "int", unit = "count"),
    ],
    rank_by = "elapsed_time",
    rank_order = RankOrder.ASC,  # Fastest time wins
    tiebreaker = "earliest_finish",
)

activity.map_config = MapConfig(
    base_layer = MapBaseLayer.TERRAIN,
    # Route and checkpoints are defined when instantiating the activity
    route_tolerance_meters = 50.0,  # 50m corridor around the route
)

activity.settings.update(
    min_age = 16,
    equipment = ["mountain_bike", "helmet"],
    safety_briefing_required = True,
)
