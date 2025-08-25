use xcap::Monitor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing cursor capture functionality...");
    
    // Test 1: Find monitor with cursor
    if let Some(monitor) = Monitor::get_monitor_with_cursor()? {
        println!("Cursor is on monitor: {}", monitor.name()?);
        
        // Test 2: Capture with cursor
        let image_with_cursor = monitor.capture_image_with_cursor()?;
        image_with_cursor.save("test_with_cursor.png")?;
        println!("Saved image with cursor to test_with_cursor.png");
        
        // Test 3: Capture without cursor
        let image_without_cursor = monitor.capture_image()?;
        image_without_cursor.save("test_without_cursor.png")?;
        println!("Saved image without cursor to test_without_cursor.png");
        
        println!("Test completed successfully!");
    } else {
        println!("No monitor found with cursor");
    }
    
    Ok(())
} 