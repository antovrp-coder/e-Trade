-- SEED CATEGORIES
INSERT INTO categories (id, name, slug, icon_url)
VALUES 
    ('c1111111-1111-1111-1111-111111111111', 'Electronics & Gadgets', 'electronics', 'https://images.unsplash.com/photo-1498049794561-7780e7231661?w=200'),
    ('c2222222-2222-2222-2222-222222222222', 'Fashion & Apparel', 'fashion', 'https://images.unsplash.com/photo-1489987707025-afc232f7ea0f?w=200'),
    ('c3333333-3333-3333-3333-333333333333', 'Home & Kitchen', 'home-kitchen', 'https://images.unsplash.com/photo-1556911220-e15b29be8c8f?w=200'),
    ('c4444444-4444-4444-4444-444444444444', 'Smart Living & Tech', 'smart-living', 'https://images.unsplash.com/photo-1550009158-9ebf69173e03?w=200')
ON CONFLICT (id) DO NOTHING;

-- SEED PRODUCTS
INSERT INTO products (id, category_id, title, description, base_price, discount_percent, thumbnail_url, sold_count, rating, review_count, is_flash_sale, flash_sale_end)
VALUES
    (
        'p1111111-1111-1111-1111-111111111111',
        'c1111111-1111-1111-1111-111111111111',
        'ANC Wireless Noise Cancelling Earbuds with LED Digital Display',
        'Bluetooth 5.3 Hi-Fi stereo sound, touch control, 48 hours playback case with rapid USB-C fast charging. IPX7 waterproof for gym and sports.',
        59.99,
        78,
        'https://images.unsplash.com/photo-1590658268037-6bf12165a8df?w=600',
        14230,
        4.85,
        3820,
        TRUE,
        NOW() + INTERVAL '2 days'
    ),
    (
        'p2222222-2222-2222-2222-222222222222',
        'c4444444-4444-4444-4444-444444444444',
        'Ultra-Slim Smartwatch with Heart Rate & SpO2 Monitor',
        '1.96 inch HD AMOLED curved screen, Bluetooth call answering, 120+ sport modes, sleep tracker, 10-day standby battery.',
        89.00,
        83,
        'https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=600',
        28910,
        4.92,
        6110,
        TRUE,
        NOW() + INTERVAL '1 day'
    ),
    (
        'p3333333-3333-3333-3333-333333333333',
        'c3333333-3333-3333-3333-333333333333',
        'Automatic Electric Gravity Salt and Pepper Grinder Set',
        'One-hand operation, adjustable coarseness, warm LED illumination, stainless steel body with high quality ceramic grinder.',
        34.50,
        65,
        'https://images.unsplash.com/photo-1584308666744-24d5c474f2ae?w=600',
        8740,
        4.78,
        1450,
        FALSE,
        NULL
    ),
    (
        'p4444444-4444-4444-4444-444444444444',
        'c2222222-2222-2222-2222-222222222222',
        'Oversized Heavyweight Vintage Washed Drop-Shoulder Hoodie',
        '450 GSM pure French Terry cotton, unisex relaxed streetwear fit with double-layered hood and ribbed kangaroo pocket.',
        65.00,
        60,
        'https://images.unsplash.com/photo-1556905055-8f358a7a47b2?w=600',
        19200,
        4.89,
        4290,
        TRUE,
        NOW() + INTERVAL '3 days'
    )
ON CONFLICT (id) DO NOTHING;

-- SEED PRODUCT VARIANTS / SKUS
INSERT INTO product_variants (id, product_id, sku, title, price, stock_quantity, image_url, attributes)
VALUES
    ('v1111111-1111-1111-1111-111111111111', 'p1111111-1111-1111-1111-111111111111', 'EARBUD-BLK', 'Midnight Black', 13.19, 450, 'https://images.unsplash.com/photo-1590658268037-6bf12165a8df?w=600', '{"color": "Midnight Black"}'),
    ('v1111111-1111-1111-1111-111111111112', 'p1111111-1111-1111-1111-111111111111', 'EARBUD-WHT', 'Glacier White', 13.19, 280, 'https://images.unsplash.com/photo-1606220588913-b3aacb4d2f46?w=600', '{"color": "Glacier White"}'),
    ('v2222222-2222-2222-2222-222222222221', 'p2222222-2222-2222-2222-222222222222', 'WATCH-SLV-44', 'Titanium Silver / 44mm', 15.13, 190, 'https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=600', '{"color": "Titanium Silver", "case_size": "44mm"}'),
    ('v2222222-2222-2222-2222-222222222222', 'p2222222-2222-2222-2222-222222222222', 'WATCH-BLK-44', 'Space Black / 44mm', 15.13, 310, 'https://images.unsplash.com/photo-1508685096489-7aacd43bd3b1?w=600', '{"color": "Space Black", "case_size": "44mm"}'),
    ('v3333333-3333-3333-3333-333333333331', 'p3333333-3333-3333-3333-333333333333', 'GRINDER-STEEL-2PK', 'Brushed Stainless (Set of 2)', 12.07, 120, 'https://images.unsplash.com/photo-1584308666744-24d5c474f2ae?w=600', '{"pack": "Set of 2", "finish": "Stainless Steel"}'),
    ('v4444444-4444-4444-4444-444444444441', 'p4444444-4444-4444-4444-444444444444', 'HOODIE-WASH-M', 'Washed Charcoal / M', 26.00, 85, 'https://images.unsplash.com/photo-1556905055-8f358a7a47b2?w=600', '{"color": "Washed Charcoal", "size": "M"}'),
    ('v4444444-4444-4444-4444-444444444442', 'p4444444-4444-4444-4444-444444444444', 'HOODIE-WASH-L', 'Washed Charcoal / L', 26.00, 140, 'https://images.unsplash.com/photo-1556905055-8f358a7a47b2?w=600', '{"color": "Washed Charcoal", "size": "L"}'),
    ('v4444444-4444-4444-4444-444444444443', 'p4444444-4444-4444-4444-444444444444', 'HOODIE-WASH-XL', 'Washed Charcoal / XL', 26.00, 110, 'https://images.unsplash.com/photo-1556905055-8f358a7a47b2?w=600', '{"color": "Washed Charcoal", "size": "XL"}')
ON CONFLICT (id) DO NOTHING;
