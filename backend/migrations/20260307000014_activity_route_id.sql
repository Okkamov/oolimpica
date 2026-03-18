ALTER TABLE activity.activity_definitions
ADD COLUMN route_id UUID REFERENCES maps.routes(id) ON DELETE SET NULL;

CREATE INDEX idx_activity_defs_route ON activity.activity_definitions(route_id);
