INSERT INTO activity.sports (id, name, description)
VALUES
    ('00000000-0000-4000-8000-000000000001', 'Running', 'Default running sport'),
    ('00000000-0000-4000-8000-000000000002', 'Cycling', 'Default cycling sport'),
    ('00000000-0000-4000-8000-000000000003', 'Swimming', 'Default swimming sport'),
    ('00000000-0000-4000-8000-000000000004', 'Walking', 'Default walking sport'),
    ('00000000-0000-4000-8000-000000000005', 'Hiking', 'Default hiking sport'),
    ('00000000-0000-4000-8000-000000000006', 'Custom', 'Fallback custom sport')
ON CONFLICT (id) DO NOTHING;
