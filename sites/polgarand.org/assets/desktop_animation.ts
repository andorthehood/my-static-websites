function animateDesktopSprite(step, render) {
    // Play the original 60 Hz simulation at half speed.
    const stepsPerSecond = 30;
    let startTime;
    let elapsed = 0;
    let completedSteps = 0;

    document.addEventListener("visibilitychange", function () {
        startTime = undefined;
    });

    function animate(timestamp) {
        if (!document.hidden) {
            if (startTime === undefined) {
                startTime = timestamp - elapsed;
            }
            elapsed = timestamp - startTime;

            const steps = elapsed * stepsPerSecond / 1000;
            const wholeSteps = Math.floor(steps);
            while (completedSteps < wholeSteps) {
                step();
                completedSteps++;
            }
            render(steps - wholeSteps);
        }
        requestAnimationFrame(animate);
    }

    // Prepare the first pair of positions for interpolation.
    step();
    render(0);
    requestAnimationFrame(animate);
}
