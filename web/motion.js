// Clean SaaS motion stack: Lenis smooth scroll + GSAP ScrollTrigger + non-trapping bottom-to-top loop
(function () {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const prog = document.getElementById("scrollProgress");
  const veil = document.getElementById("loopVeil");
  const loopPortal = document.getElementById("loopPortal");
  const loopBar = document.getElementById("loopBar");
  const loopToggle = document.getElementById("loopToggle");
  const loopNowBtn = document.getElementById("loopNowBtn");

  // Always update top scroll hairline cleanly
  function updateProgress() {
    if (!prog) return;
    const max = Math.max(1, document.documentElement.scrollHeight - window.innerHeight);
    prog.style.transform = `scaleX(${Math.min(1, Math.max(0, window.scrollY / max)).toFixed(4)})`;
  }
  window.addEventListener("scroll", updateProgress, { passive: true });
  updateProgress();

  // Initialize Lenis + GSAP ScrollTrigger when CDN scripts are available
  let lenis = null;
  if (!reduced && window.Lenis) {
    lenis = new window.Lenis({
      duration: 1.08,
      easing: (t) => Math.min(1, 1.001 - Math.pow(2, -10 * t)),
      smoothWheel: true,
    });
    lenis.on("scroll", () => {
      updateProgress();
      if (window.ScrollTrigger) window.ScrollTrigger.update();
    });
    if (window.gsap) {
      window.gsap.ticker.add((time) => lenis.raf(time * 1000));
      window.gsap.ticker.lagSmoothing(0);
    } else {
      const raf = (t) => { lenis.raf(t); requestAnimationFrame(raf); };
      requestAnimationFrame(raf);
    }
  }

  // Smooth hero choreography & scroll-linked 3D parallax (Linear / Apple style)
  if (!reduced && window.gsap && window.ScrollTrigger) {
    const gsap = window.gsap;
    const ScrollTrigger = window.ScrollTrigger;
    gsap.registerPlugin(ScrollTrigger);

    // Subtle hero staggered arrival + blur-to-sharp word kinetic reveal
    const heroH1 = document.querySelector(".hero h1");
    if (heroH1) {
      const words = heroH1.textContent.trim().split(/\s+/);
      heroH1.innerHTML = words.map((w) => `<span class="kword">${w}</span>`).join(" ");
      gsap.from(".hero h1 .kword", {
        y: 26,
        opacity: 0,
        filter: "blur(8px)",
        duration: 0.72,
        stagger: 0.065,
        ease: "power3.out",
        clearProps: "transform,opacity,filter",
      });
    }
    gsap.from(".hero-copy > :not(h1)", {
      y: 18,
      opacity: 0,
      duration: 0.68,
      stagger: 0.08,
      delay: 0.12,
      ease: "power3.out",
      clearProps: "transform,opacity",
    });

    // Blur-to-sharp reveal for every section heading (h2) on scroll
    gsap.utils.toArray(".section-head h2, .split-section h2, .perf-head h2").forEach((h2) => {
      gsap.from(h2, {
        y: 22,
        opacity: 0,
        filter: "blur(6px)",
        duration: 0.72,
        ease: "power3.out",
        clearProps: "transform,opacity,filter",
        scrollTrigger: { trigger: h2, start: "top 88%", once: true },
      });
    });

    // Subtle metric count-up on load
    document.querySelectorAll(".metric strong").forEach((el) => {
      const txt = el.textContent.trim();
      const m = txt.match(/^(~?)([\d.,]+)(.*)$/);
      if (!m) return;
      const prefix = m[1], num = parseFloat(m[2].replace(",", "")), suffix = m[3];
      if (!isFinite(num) || num === 0) return;
      const isInt = !m[2].includes(".");
      const obj = { v: 0 };
      gsap.to(obj, {
        v: num,
        duration: 1.25,
        delay: 0.25,
        ease: "power2.out",
        onUpdate: () => {
          const val = isInt ? Math.round(obj.v).toLocaleString("en-US") : obj.v.toFixed(m[2].split(".")[1].length);
          el.textContent = `${prefix}${val}${suffix}`;
        },
        onComplete: () => { el.textContent = txt; },
      });
    });

    // Subtle 3D tilt-to-flat scroll scrub on showcase cards
    [".perf-highlight", ".stage-wrap", ".film-card"].forEach((sel) => {
      const el = document.querySelector(sel);
      if (!el) return;
      gsap.fromTo(
        el,
        { rotateX: 4, y: 26, scale: 0.975, transformPerspective: 1100 },
        {
          rotateX: 0,
          y: 0,
          scale: 1,
          ease: "none",
          scrollTrigger: {
            trigger: el,
            start: "top 92%",
            end: "top 42%",
            scrub: 0.65,
          },
        }
      );
    });

    // Staggered shortcut cards reveal
    gsap.from(".s-card", {
      y: 18,
      opacity: 0,
      duration: 0.55,
      stagger: 0.06,
      ease: "power2.out",
      clearProps: "transform,opacity",
      scrollTrigger: { trigger: "#shortcuts", start: "top 82%", once: true },
    });

    // Subtle hover 3D tilt on Launch Film card & Perf Highlight
    [".perf-highlight", ".film-card"].forEach((sel) => {
      const el = document.querySelector(sel);
      if (!el) return;
      el.addEventListener("mousemove", (e) => {
        const r = el.getBoundingClientRect();
        const x = (e.clientX - r.left) / r.width - 0.5;
        const y = (e.clientY - r.top) / r.height - 0.5;
        el.style.transform = `perspective(1200px) rotateX(${(-y * 2.2).toFixed(2)}deg) rotateY(${(x * 2.6).toFixed(2)}deg)`;
      });
      el.addEventListener("mouseleave", () => { el.style.transform = ""; });
    });
  }

  // Keep dock clock synced live
  const dockClock = document.getElementById("dockClock");
  function tickDock() {
    if (dockClock) dockClock.textContent = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  }
  tickDock();
  setInterval(tickDock, 15000);

  // Non-trapping Seamless Bottom-to-Top Auto-Loop
  let autoLoop = true;
  let isLooping = false;
  let dwellStart = 0;
  let rafLoop = null;
  const DWELL_MS = 2200;

  function triggerLoopTop() {
    if (isLooping) return;
    isLooping = true;
    dwellStart = 0;
    if (loopBar) loopBar.style.transform = "scaleX(0)";
    if (veil) veil.classList.add("active");
    setTimeout(() => {
      if (lenis) lenis.scrollTo(0, { immediate: true });
      else window.scrollTo({ top: 0, behavior: "instant" });
      updateProgress();
      setTimeout(() => {
        if (veil) veil.classList.remove("active");
        setTimeout(() => { isLooping = false; }, 380);
      }, 90);
    }, 300);
  }

  loopNowBtn?.addEventListener("click", triggerLoopTop);
  loopToggle?.addEventListener("click", () => {
    autoLoop = !autoLoop;
    loopToggle.setAttribute("aria-pressed", String(autoLoop));
    loopToggle.textContent = `Auto-loop: ${autoLoop ? "On" : "Off"}`;
    dwellStart = 0;
    if (loopBar) loopBar.style.transform = "scaleX(0)";
  });

  if (loopPortal && !reduced) {
    const step = (now) => {
      const distBottom = document.documentElement.scrollHeight - (window.scrollY + window.innerHeight);
      const atBottom = distBottom <= 24;
      if (autoLoop && atBottom && !isLooping && !document.hidden) {
        if (!dwellStart) dwellStart = now;
        const pct = Math.min(1, (now - dwellStart) / DWELL_MS);
        if (loopBar) loopBar.style.transform = `scaleX(${pct.toFixed(4)})`;
        if (pct >= 1) triggerLoopTop();
      } else {
        dwellStart = 0;
        if (loopBar) loopBar.style.transform = "scaleX(0)";
      }
      rafLoop = requestAnimationFrame(step);
    };
    rafLoop = requestAnimationFrame(step);
  }
})();
