// Clean SaaS motion stack: Lenis smooth scroll + GSAP ScrollTrigger + True 1:1 Infinite Hero Clone Loop
(function () {
  const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const prog = document.getElementById("scrollProgress");
  const loopSeam = document.getElementById("loopSeam");
  const loopToggle = document.getElementById("loopToggle");
  const cloneWrap = document.getElementById("infiniteHeroClone");
  const cloneInner = document.getElementById("infiniteCloneInner");

  // Populate 1:1 pixel-exact visual mirror of Hero + Perf + top of Stage!
  // Zero scale/blur difference at wraparound line so the eye sees a continuous scroll.
  const realHeroCopy = document.querySelector("#top .hero-copy");
  const realPerf = document.querySelector("#top .perf-highlight");
  const realStage = document.querySelector("#sandbox");
  const bridgeCat = document.getElementById("bridgeCat");
  let cloneHeroCopy = null;

  function buildClone() {
    if (!cloneInner || !realHeroCopy) return;
    cloneInner.innerHTML = "";
    const hClone = realHeroCopy.cloneNode(true);
    hClone.querySelectorAll("[id]").forEach((el) => el.removeAttribute("id"));
    // Keep final metric values crisp (never mid-count-up)
    const realMetrics = realHeroCopy.querySelectorAll(".metric strong");
    hClone.querySelectorAll(".metric strong").forEach((el, i) => {
      if (realMetrics[i]?.dataset.final) el.textContent = realMetrics[i].dataset.final;
    });
    hClone.style.opacity = "1";
    hClone.style.transform = "none";
    hClone.style.filter = "none";
    hClone.querySelectorAll("*").forEach((el) => {
      el.style.opacity = "";
      el.style.transform = "";
      el.style.filter = "";
    });
    cloneInner.appendChild(hClone);
    cloneHeroCopy = hClone;
    if (realPerf) {
      const pClone = realPerf.cloneNode(true);
      pClone.removeAttribute("id");
      pClone.style.transform = "none";
      pClone.style.opacity = "1";
      cloneInner.appendChild(pClone);
    }
    if (realStage) {
      const sClone = realStage.cloneNode(true);
      sClone.removeAttribute("id");
      sClone.querySelectorAll("[id]").forEach((el) => el.removeAttribute("id"));
      sClone.style.transform = "none";
      sClone.style.opacity = "1";
      cloneInner.appendChild(sClone);
    }
  }
  // Record final hero metric text before count-up mutates it
  document.querySelectorAll("#top .metric strong").forEach((el) => {
    el.dataset.final = el.textContent.trim();
  });
  buildClone();

  // Compute exact vertical offset of realHeroCopy relative to scrollY = 0
  function realHeroY() {
    if (!realHeroCopy) return 0;
    return realHeroCopy.getBoundingClientRect().top + window.scrollY;
  }
  function alignClonePadding() {
    if (!cloneInner || !realHeroCopy) return;
    // Match real top padding under the fixed header exactly so swap is 0.0 px!
    cloneInner.style.paddingTop = `${Math.max(64, Math.round(realHeroY()))}px`;
  }
  alignClonePadding();
  window.addEventListener("resize", () => {
    alignClonePadding();
    if (window.ScrollTrigger) window.ScrollTrigger.refresh();
  });

  function updateProgress() {
    if (!prog) return;
    const stopEl = loopSeam || document.body;
    const max = Math.max(1, (stopEl.offsetTop || document.documentElement.scrollHeight) - window.innerHeight);
    prog.style.transform = `scaleX(${Math.min(1, Math.max(0, window.scrollY / max)).toFixed(4)})`;
  }
  window.addEventListener("scroll", updateProgress, { passive: true });
  updateProgress();

  // Scroll-triggered Launch Film autoplay (starts muted for reliable browser autoplay; pauses when offscreen)
  const film = document.getElementById("launchFilm");
  const unmuteBtn = document.getElementById("filmUnmuteBtn");
  if (film && "IntersectionObserver" in window && !reduced) {
    film.muted = true;
    film.playsInline = true;
    let userPaused = false;
    let autoPlaying = false;
    film.addEventListener("pause", () => { if (autoPlaying) userPaused = true; });
    film.addEventListener("play", () => { if (!film.muted) userPaused = false; });
    if (unmuteBtn) unmuteBtn.textContent = "Unmute Sound";
    const videoIO = new IntersectionObserver((entries) => {
      entries.forEach((ent) => {
        if (ent.isIntersecting && ent.intersectionRatio >= 0.38) {
          if (!userPaused && film.paused) {
            autoPlaying = true;
            film.play().then(() => {
              if (unmuteBtn) unmuteBtn.textContent = film.muted ? "Unmute Sound" : "Sound On";
            }).catch(() => {});
          }
        } else if (!ent.isIntersecting && !film.paused) {
          autoPlaying = false;
          film.pause();
        }
      });
    }, { threshold: [0, 0.38, 0.7] });
    videoIO.observe(film);
  }

  // Keep dock clock synced live
  const dockClock = document.getElementById("dockClock");
  function tickDock() {
    if (dockClock) dockClock.textContent = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
  }
  tickDock();
  setInterval(tickDock, 15000);

  // Initialize Lenis + GSAP ScrollTrigger when CDN scripts are available
  let lenis = null;
  if (!reduced && window.Lenis) {
    lenis = new window.Lenis({
      duration: 1.05,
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

  // Smooth hero choreography, scroll-linked 3D parallax & portal entrance on Hero clone
  if (!reduced && window.gsap && window.ScrollTrigger) {
    const gsap = window.gsap;
    const ScrollTrigger = window.ScrollTrigger;
    gsap.registerPlugin(ScrollTrigger);

    // Hero word-by-word blur-to-sharp reveal (on REAL hero only)
    const heroH1 = document.querySelector("#top .hero h1");
    if (heroH1) {
      const words = heroH1.textContent.trim().split(/\s+/);
      heroH1.innerHTML = words.map((w) => `<span class="kword">${w}</span>`).join(" ");
      gsap.from("#top .hero h1 .kword", {
        y: 26,
        opacity: 0,
        filter: "blur(8px)",
        duration: 0.72,
        stagger: 0.065,
        ease: "power3.out",
        clearProps: "transform,opacity,filter",
      });
    }
    gsap.from("#top .hero-copy > :not(h1)", {
      y: 18,
      opacity: 0,
      duration: 0.68,
      stagger: 0.08,
      delay: 0.12,
      ease: "power3.out",
      clearProps: "transform,opacity",
    });

    // Blur-to-sharp reveal for every section heading (h2)
    gsap.utils.toArray(".section-head h2, .split-section h2, #top .perf-head h2").forEach((h2) => {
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

    // Metric count-up on load (real hero only)
    document.querySelectorAll("#top .metric strong").forEach((el) => {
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

    // 3D tilt-to-flat scroll scrub on showcase cards
    ["#top .perf-highlight", ".stage-wrap", ".film-card"].forEach((sel) => {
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
          scrollTrigger: { trigger: el, start: "top 92%", end: "top 42%", scrub: 0.65 },
        }
      );
    });

    // Wake Pip cat gently as the Night → Dawn bridge enters view!
    if (loopSeam && bridgeCat) {
      ScrollTrigger.create({
        trigger: loopSeam,
        start: "top 68%",
        end: "bottom 20%",
        onEnter: () => bridgeCat.classList.add("awake"),
        onLeaveBack: () => bridgeCat.classList.remove("awake"),
      });
    }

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
  }

  // TRUE 0.0 px PIXEL-EXACT WRAPAROUND — zero snap, zero blackout, zero blur jump!
  // Because `cloneHeroCopy` is already 100% flat/opaque/sharp with exact realHeroY padding,
  // mapping `cloneTop === C` → `scrollY = H0 - C` leaves EVERY pixel on screen identical.
  let loopOn = true;
  let lastY = window.scrollY;
  let seamLock = false;

  loopToggle?.addEventListener("click", () => {
    loopOn = !loopOn;
    loopToggle.setAttribute("aria-pressed", String(loopOn));
    const lbl = loopToggle.querySelector("span");
    if (lbl) lbl.textContent = `Loop: ${loopOn ? "On" : "Off"}`;
    else loopToggle.textContent = `Loop: ${loopOn ? "On" : "Off"}`;
    loopSeam?.classList.toggle("off", !loopOn);
    cloneWrap?.classList.toggle("off", !loopOn);
    if (window.ScrollTrigger) window.ScrollTrigger.refresh();
  });

  function checkSeam() {
    if (!loopOn || !cloneHeroCopy || reduced || seamLock) {
      lastY = window.scrollY;
      return;
    }
    const y = window.scrollY;
    const h0 = realHeroY();
    const cTop = cloneHeroCopy.getBoundingClientRect().top;
    // Trigger as soon as cloneHeroCopy crosses realHeroCopy's resting y=0 viewport position
    if (y > lastY && cTop <= h0) {
      seamLock = true;
      const targetY = Math.max(0, h0 - cTop);
      if (lenis) lenis.scrollTo(targetY, { immediate: true });
      else window.scrollTo({ top: targetY, behavior: "instant" });
      lastY = targetY;
      updateProgress();
      requestAnimationFrame(() => {
        seamLock = false;
      });
      return;
    }
    lastY = y;
  }

  window.addEventListener("scroll", checkSeam, { passive: true });
  if (lenis) lenis.on("scroll", checkSeam);
})();
