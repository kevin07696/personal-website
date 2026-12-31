// Play demo videos only while they are on screen. Markup sets preload="none",
// so nothing downloads until a video scrolls into view. Visitors who prefer
// reduced motion or data saving get the still image and can press play.
(function () {
    var calm = matchMedia('(prefers-reduced-motion: reduce)').matches;
    var saveData = navigator.connection && navigator.connection.saveData;
    if (calm || saveData || !('IntersectionObserver' in window)) return;

    var observer = new IntersectionObserver(function (entries) {
        entries.forEach(function (entry) {
            var video = entry.target;
            if (entry.isIntersecting) {
                // Don't restart a video the visitor paused.
                if (!video.dataset.userPaused) video.play().catch(function () {});
            } else if (!video.paused) {
                video.dataset.autoPaused = '1';
                video.pause();
            }
        });
    }, { threshold: 0.25 });

    document.querySelectorAll('.demo-video video').forEach(function (video) {
        video.addEventListener('pause', function () {
            if (video.dataset.autoPaused) delete video.dataset.autoPaused;
            else video.dataset.userPaused = '1';
        });
        video.addEventListener('play', function () { delete video.dataset.userPaused; });
        observer.observe(video);
    });
})();
