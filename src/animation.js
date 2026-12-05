/**
 * Yeti Animation — adapted from Darin Senneff's original animated SVG avatar.
 * Uses GSAP v3 for eye-tracking and arm-cover animations.
 * Mouth stays closed at all times (no morph transitions).
 * Selectors adapted from justin-calleja/login-page cartoon.js.
 */
(function () {
  var email = document.querySelector('#textInput'),
      mySVG = document.querySelector('.cartoon-container'),
      armL = document.querySelector('.armL'),
      armR = document.querySelector('.armR'),
      eyeL = document.querySelector('.eyeL'),
      eyeR = document.querySelector('.eyeR'),
      nose = document.querySelector('.nose'),
      mouth = document.querySelector('.mouth'),
      chin = document.querySelector('.chin'),
      face = document.querySelector('.face'),
      eyebrow = document.querySelector('.eyebrow'),
      outerEarL = document.querySelector('.earL .outerEar'),
      outerEarR = document.querySelector('.earR .outerEar'),
      earHairL = document.querySelector('.earL .earHair'),
      earHairR = document.querySelector('.earR .earHair'),
      hair = document.querySelector('.hair');

  var eyeMaxHorizD = 20, eyeMaxVertD = 10, noseMaxHorizD = 23, noseMaxVertD = 10;
  var screenCenter, svgCoords;

  function getAngle(x1, y1, x2, y2) { return Math.atan2(y1 - y2, x1 - x2); }

  function getPosition(el) {
    var xPos = 0, yPos = 0;
    while (el) {
      if (el.tagName == "BODY") {
        xPos += (el.offsetLeft - (el.scrollLeft || document.documentElement.scrollLeft) + el.clientLeft);
        yPos += (el.offsetTop - (el.scrollTop || document.documentElement.scrollTop) + el.clientTop);
      } else {
        xPos += (el.offsetLeft - el.scrollLeft + el.clientLeft);
        yPos += (el.offsetTop - el.scrollTop + el.clientTop);
      }
      el = el.offsetParent;
    }
    return { x: xPos, y: yPos };
  }

  function getCoord() {
    var carPos = email.selectionEnd,
        div = document.createElement('div'),
        span = document.createElement('span'),
        copyStyle = getComputedStyle(email);
    [].forEach.call(copyStyle, function (prop) { div.style[prop] = copyStyle[prop]; });
    div.style.position = 'absolute';
    div.style.visibility = 'hidden';
    document.body.appendChild(div);
    div.textContent = email.value.substr(0, carPos);
    span.textContent = email.value.substr(carPos) || '.';
    div.appendChild(span);

    var emailCoords = getPosition(email);
    var caretCoords = getPosition(span);
    svgCoords = getPosition(mySVG);
    screenCenter = svgCoords.x + (mySVG.offsetWidth / 2);
    var caretPos = caretCoords.x + emailCoords.x;
    var dFromC = screenCenter - caretPos;

    var eyeLCoords = { x: svgCoords.x + 84, y: svgCoords.y + 76 };
    var eyeRCoords = { x: svgCoords.x + 113, y: svgCoords.y + 76 };
    var noseCoords = { x: svgCoords.x + 97, y: svgCoords.y + 81 };
    var mouthCoords = { x: svgCoords.x + 100, y: svgCoords.y + 100 };
    var targetX = emailCoords.x + caretCoords.x, targetY = emailCoords.y + 25;

    var eyeLAngle = getAngle(eyeLCoords.x, eyeLCoords.y, targetX, targetY);
    var eyeRAngle = getAngle(eyeRCoords.x, eyeRCoords.y, targetX, targetY);
    var noseAngle = getAngle(noseCoords.x, noseCoords.y, targetX, targetY);
    var mouthAngle = getAngle(mouthCoords.x, mouthCoords.y, targetX, targetY);

    var mouthX = Math.cos(mouthAngle) * noseMaxHorizD;
    var mouthY = Math.sin(mouthAngle) * noseMaxVertD;
    var mouthR = Math.cos(mouthAngle) * 6;
    var chinS = 1 - ((dFromC * .15) / 100);
    if (chinS > 1) chinS = 1 - (chinS - 1);

    gsap.to(eyeL, { duration: 1, x: -(Math.cos(eyeLAngle) * eyeMaxHorizD), y: -(Math.sin(eyeLAngle) * eyeMaxVertD), ease: 'expo.out' });
    gsap.to(eyeR, { duration: 1, x: -(Math.cos(eyeRAngle) * eyeMaxHorizD), y: -(Math.sin(eyeRAngle) * eyeMaxVertD), ease: 'expo.out' });
    gsap.to(nose, { duration: 1, x: -(Math.cos(noseAngle) * noseMaxHorizD), y: -(Math.sin(noseAngle) * noseMaxVertD), rotation: mouthR, transformOrigin: 'center center', ease: 'expo.out' });
    gsap.to(mouth, { duration: 1, x: -mouthX, y: -mouthY, rotation: mouthR, transformOrigin: 'center center', ease: 'expo.out' });
    gsap.to(chin, { duration: 1, x: -mouthX * .8, y: -mouthY * .5, scaleY: chinS, ease: 'expo.out' });
    gsap.to(face, { duration: 1, x: -mouthX * .3, y: -mouthY * .4, skewX: -(Math.cos(mouthAngle) * 5), transformOrigin: 'center top', ease: 'expo.out' });
    gsap.to(eyebrow, { duration: 1, x: -mouthX * .3, y: -mouthY * .4, skewX: -(Math.cos(mouthAngle) * 25), transformOrigin: 'center top', ease: 'expo.out' });
    gsap.to(outerEarL, { duration: 1, x: Math.cos(mouthAngle) * 4, y: -(Math.cos(mouthAngle) * 5), ease: 'expo.out' });
    gsap.to(outerEarR, { duration: 1, x: Math.cos(mouthAngle) * 4, y: Math.cos(mouthAngle) * 5, ease: 'expo.out' });
    gsap.to(earHairL, { duration: 1, x: -(Math.cos(mouthAngle) * 4), y: -(Math.cos(mouthAngle) * 5), ease: 'expo.out' });
    gsap.to(earHairR, { duration: 1, x: -(Math.cos(mouthAngle) * 4), y: Math.cos(mouthAngle) * 5, ease: 'expo.out' });
    gsap.to(hair, { duration: 1, x: Math.cos(mouthAngle) * 6, scaleY: 1.2, transformOrigin: 'center bottom', ease: 'expo.out' });

    document.body.removeChild(div);
  }

  function onEmailInput() {
    if (!isCovering) getCoord();
  }

  function onEmailFocus() { if (!isCovering) getCoord(); }
  function onEmailBlur() { if (!isCovering) resetFace(); }

  var isCovering = false;

  function coverEyes() {
    // Kill any in-flight arm/face tweens to prevent race conditions on rapid toggling
    gsap.killTweensOf([armL, armR, eyeL, eyeR, nose, mouth, chin, face, eyebrow,
                       outerEarL, outerEarR, earHairL, earHairR, hair]);
    isCovering = true;

    // Reset face to neutral so eyes don't peek below the hands
    gsap.to([eyeL, eyeR], { duration: .3, x: 0, y: 0, ease: 'expo.out' });
    gsap.to(nose, { duration: .3, x: 0, y: 0, rotation: 0, scaleX: 1, scaleY: 1, ease: 'expo.out' });
    gsap.to(mouth, { duration: .3, x: 0, y: 0, rotation: 0, ease: 'expo.out' });
    gsap.to(chin, { duration: .3, x: 0, y: 0, scaleY: 1, ease: 'expo.out' });
    gsap.to([face, eyebrow], { duration: .3, x: 0, y: 0, skewX: 0, ease: 'expo.out' });
    gsap.to([outerEarL, outerEarR, earHairL, earHairR, hair], { duration: .3, x: 0, y: 0, scaleY: 1, ease: 'expo.out' });

    // Bring hands up to cover eyes
    gsap.to(armL, { duration: .45, x: -93, y: 2, rotation: 0, ease: 'quad.out' });
    gsap.to(armR, { duration: .45, x: -93, y: 2, rotation: 0, ease: 'quad.out', delay: .1 });
  }

  function uncoverEyes() {
    // Kill any in-flight arm tweens to prevent race conditions on rapid toggling
    gsap.killTweensOf([armL, armR]);
    isCovering = false;

    gsap.to(armL, { duration: 1.35, y: 220, ease: 'quad.out' });
    gsap.to(armL, { duration: 1.35, rotation: 105, ease: 'quad.out', delay: .1 });
    gsap.to(armR, { duration: 1.35, y: 220, ease: 'quad.out' });
    gsap.to(armR, { duration: 1.35, rotation: -105, ease: 'quad.out', delay: .1 });
  }

  function resetFace() {
    gsap.to([eyeL, eyeR], { duration: 1, x: 0, y: 0, ease: 'expo.out' });
    gsap.to(nose, { duration: 1, x: 0, y: 0, scaleX: 1, scaleY: 1, ease: 'expo.out' });
    gsap.to(mouth, { duration: 1, x: 0, y: 0, rotation: 0, ease: 'expo.out' });
    gsap.to(chin, { duration: 1, x: 0, y: 0, scaleY: 1, ease: 'expo.out' });
    gsap.to([face, eyebrow], { duration: 1, x: 0, y: 0, skewX: 0, ease: 'expo.out' });
    gsap.to([outerEarL, outerEarR, earHairL, earHairR, hair], { duration: 1, x: 0, y: 0, scaleY: 1, ease: 'expo.out' });
  }

  // Init
  email.addEventListener('focus', onEmailFocus);
  email.addEventListener('blur', onEmailBlur);
  email.addEventListener('input', onEmailInput);
  gsap.set(armL, { x: -93, y: 220, rotation: 105, transformOrigin: 'top left' });
  gsap.set(armR, { x: -93, y: 220, rotation: -105, transformOrigin: 'top right' });

  function rebind() {
    // Detach from old element
    email.removeEventListener('focus', onEmailFocus);
    email.removeEventListener('blur', onEmailBlur);
    email.removeEventListener('input', onEmailInput);
    // Re-query and attach to current element
    email = document.querySelector('#textInput');
    email.addEventListener('focus', onEmailFocus);
    email.addEventListener('blur', onEmailBlur);
    email.addEventListener('input', onEmailInput);
  }

  // ── Blow animation (smoke cloud, mouth morph, cheek puff) ──
  var mouthBG = document.querySelector('.mouthBG'),
      mouthBlowBG = document.querySelector('.mouthBlowBG'),
      cheekL = document.querySelector('.cheekL'),
      cheekR = document.querySelector('.cheekR'),
      cartoonWrapper = document.getElementById('cartoonWrapper');
  var isBlowing = false;

  function spawnSmokeCloud(onTextClear) {
    var wrapperRect = cartoonWrapper.getBoundingClientRect();
    var inputRect = email.getBoundingClientRect();

    var originX = wrapperRect.left + wrapperRect.width / 2;
    var originY = wrapperRect.top + wrapperRect.height * 0.78;
    var targetX = inputRect.left + inputRect.width * 0.4;
    var targetY = inputRect.top + inputRect.height / 2;

    var puffCount = 5;
    var textCleared = false;
    for (var i = 0; i < puffCount; i++) {
      (function (index) {
        var puff = document.createElement('div');
        puff.className = 'smoke-puff';
        document.body.appendChild(puff);

        var size = 16 + Math.random() * 18;
        var delay = index * 0.05;
        var spreadX = (Math.random() - 0.5) * 24;
        var spreadY = (Math.random() - 0.5) * 16;

        puff.style.width = size + 'px';
        puff.style.height = size + 'px';
        puff.style.left = (originX - size / 2) + 'px';
        puff.style.top = (originY - size / 2) + 'px';

        gsap.to(puff, { duration: 0.12, opacity: 0.7, scale: 1.1, delay: delay, ease: 'power2.out' });
        gsap.to(puff, {
          duration: 0.45 + Math.random() * 0.15,
          x: (targetX - originX) + spreadX,
          y: (targetY - originY) + spreadY,
          scale: 1.5 + Math.random() * 0.4,
          delay: delay + 0.08,
          ease: 'power1.out',
          onComplete: function () {
            if (!textCleared && onTextClear) { textCleared = true; onTextClear(); }
          }
        });
        gsap.to(puff, {
          duration: 0.3, opacity: 0, delay: delay + 0.35, ease: 'power1.in',
          onComplete: function () { if (puff.parentNode) puff.parentNode.removeChild(puff); }
        });
      })(i);
    }
  }

  function resetBlowState() {
    mouthBlowBG.style.display = 'none';
    mouthBG.style.display = 'block';
    gsap.set(mouthBlowBG, { attr: { rx: 4, ry: 3.5 } });
    isBlowing = false;
  }

  function blowText(onDone) {
    if (isBlowing) return;
    isBlowing = true;

    if (isCovering) {
      mouthBG.style.display = 'none';
      mouthBlowBG.style.display = 'block';
      spawnSmokeCloud(function () { if (onDone) onDone(); });
      setTimeout(resetBlowState, 700);
      return;
    }

    gsap.to(cheekL, { duration: 0.3, attr: { rx: 7, ry: 5 }, opacity: 0.55, ease: 'power2.out' });
    gsap.to(cheekR, { duration: 0.3, attr: { rx: 7, ry: 5 }, opacity: 0.55, ease: 'power2.out' });
    gsap.to([eyeL, eyeR], { duration: 0.25, scaleY: 0.7, transformOrigin: 'center center', ease: 'power2.out' });

    setTimeout(function () {
      mouthBG.style.display = 'none';
      mouthBlowBG.style.display = 'block';
      gsap.fromTo(mouthBlowBG, { attr: { rx: 3, ry: 2.5 } }, { duration: 0.2, attr: { rx: 5, ry: 4 }, ease: 'power2.out' });

      gsap.to(cheekL, { duration: 0.4, attr: { rx: 0, ry: 0 }, opacity: 0, ease: 'power2.in' });
      gsap.to(cheekR, { duration: 0.4, attr: { rx: 0, ry: 0 }, opacity: 0, ease: 'power2.in' });
      gsap.to([eyeL, eyeR], { duration: 0.35, scaleY: 1, ease: 'power2.out', delay: 0.2 });

      spawnSmokeCloud(function () { if (onDone) onDone(); });
      setTimeout(resetBlowState, 700);
    }, 300);
  }

  // ── Reactions: startled on cancel, cheering on success ──
  // One reaction at a time; a new one (or blowText) ends the previous cleanly.
  var mouthOutline = document.querySelector('.mouthOutline'),
      mouthLargeBG = document.querySelector('.mouthLargeBG'),
      tooth = document.querySelector('.tooth'),
      reaction = null;

  function restoreMouth() {
    mouthBlowBG.style.display = 'none';
    mouthLargeBG.style.display = 'none';
    mouthBG.style.display = 'block';
    mouthOutline.style.display = 'block';
    tooth.style.display = 'block';
    gsap.set(mouthBlowBG, { attr: { rx: 4, ry: 3.5 } });
  }

  function endReaction() {
    if (!reaction) return;
    reaction.kill();
    reaction = null;
    if (typeof headG !== 'undefined' && headG) gsap.set(headG, { x: 0, rotation: 0, scaleX: 1 });
    restoreMouth();
    gsap.set([eyeL, eyeR], { scale: 1, scaleY: 1 });
    gsap.set(eyebrow, { y: 0, rotation: 0 });
    gsap.set(mouth, { scaleX: 1, scaleY: 1, y: 0 });
    gsap.set([eyeL, eyeR], { y: 0 });
    gsap.set(mouthLargeBG, { scaleX: 1, scaleY: 1 });
    gsap.set(mouthOutline, { attr: { 'stroke-width': 2.5 } });
    gsap.set([cheekL, cheekR], { attr: { rx: 0, ry: 0, fill: '#b8dced' }, opacity: 0, x: 0, y: 0 });
    gsap.set(mySVG, { x: 0, y: 0 });
  }

  // Cancel: a sad look - small downturned mouth, eyes droop and look down,
  // brow lifts a little and the head sinks slowly.
  function startled() {
    if (isBlowing) return;
    endReaction();
    var covering = isCovering;
    var tl = gsap.timeline({ onComplete: function () { reaction = null; restoreMouth(); } });
    reaction = tl;

    tl.to(mouth, { duration: .5, scaleX: .7, scaleY: -.8, y: 2, transformOrigin: 'center center', ease: 'power2.out' }, 0);
    tl.to(mySVG, { duration: .6, y: 4, ease: 'sine.out' }, 0);
    if (!covering) {
      tl.to([eyeL, eyeR], { duration: .5, y: 3, scaleY: .8, transformOrigin: 'center center', ease: 'power2.out' }, 0);
      tl.to(eyebrow, { duration: .5, y: -3, ease: 'power2.out' }, 0);
    }
    // Hold the look, then recover slowly.
    tl.to(mouth, { duration: .5, scaleX: 1, scaleY: 1, y: 0, ease: 'power2.inOut' }, 1.8);
    tl.to(mySVG, { duration: .5, y: 0, ease: 'power2.inOut' }, 1.8);
    if (!covering) {
      tl.to([eyeL, eyeR], { duration: .5, y: 0, scaleY: 1, ease: 'power2.inOut' }, 1.8);
      tl.to(eyebrow, { duration: .5, y: 0, ease: 'power2.inOut' }, 1.8);
    }
  }

  // onDone runs when the cheer has finished (or right away if it cannot run / is cut short).
  function cheer(onDone) {
    if (isBlowing) { if (onDone) onDone(); return; }
    endReaction();
    var covering = isCovering;
    var done = false;
    function finish() { if (!done) { done = true; if (onDone) onDone(); } }
    var tl = gsap.timeline({ onComplete: function () { reaction = null; restoreMouth(); finish(); },
                             onInterrupt: finish });
    reaction = tl;

    tl.call(function () { tooth.style.display = 'none'; });
    // Broad closed-mouth grin (the normal smile stretched) and rosy cheeks.
    gsap.set([cheekL, cheekR], { attr: { fill: '#f2a0b0' } });
    // Keep the blush clear of the stretched grin: outward and a bit up.
    gsap.set(cheekL, { x: -7, y: -4 });
    gsap.set(cheekR, { x: 7, y: -4 });
    tl.to(mouth, { duration: .25, scaleX: 1.5, scaleY: 1.35, transformOrigin: 'center center', ease: 'back.out(2)' }, 0);
    // Counter the scale on the outline so the line keeps its normal thickness.
    tl.to(mouthOutline, { duration: .25, attr: { 'stroke-width': 1.75 }, ease: 'back.out(2)' }, 0);
    tl.to([cheekL, cheekR], { duration: .25, attr: { rx: 8, ry: 5 }, opacity: .75, ease: 'power2.out' }, 0);
    // One small hop.
    tl.to(mySVG, { duration: .16, y: -7, ease: 'power2.out', yoyo: true, repeat: 3 }, 0);
    if (!covering) {
      // Happy squint with raised brows.
      tl.to([eyeL, eyeR], { duration: .2, scaleY: .35, transformOrigin: 'center center', ease: 'power2.out' }, 0);
      tl.to(eyebrow, { duration: .25, y: -5, ease: 'power2.out' }, 0);
      tl.to([eyeL, eyeR], { duration: .3, scaleY: 1, ease: 'power2.inOut' }, 1.6);
      tl.to(eyebrow, { duration: .3, y: 0, ease: 'power2.inOut' }, 1.6);
    }
    tl.to(mouth, { duration: .3, scaleX: 1, scaleY: 1, ease: 'power2.in' }, 1.6);
    tl.to(mouthOutline, { duration: .3, attr: { 'stroke-width': 2.5 }, ease: 'power2.in' }, 1.6);
    tl.to([cheekL, cheekR], { duration: .4, attr: { rx: 0, ry: 0 }, opacity: 0, ease: 'power2.in' }, 1.6);
    tl.set([cheekL, cheekR], { attr: { fill: '#b8dced' }, x: 0, y: 0 });
  }

  // Cover/uncover and blowText change the face too; finish any running reaction first.
  var baseCoverEyes = coverEyes, baseUncoverEyes = uncoverEyes, baseBlowText = blowText;
  coverEyes = function () { endReaction(); baseCoverEyes(); };
  uncoverEyes = function () { endReaction(); baseUncoverEyes(); };
  blowText = function (onDone) { endReaction(); baseBlowText(onDone); };

  // ── Strain while typing long texts ──
  // Sweat drops run down the temple, eyes narrow and he blows a stream of air at
  // his forehead now and then, blowing his jagged fringe up. On pause he
  // flicks the sweat off and sighs. stopStrain() restores everything.
  var SVG_NS = 'http://www.w3.org/2000/svg',
      sweatDrops = [].slice.call(document.querySelectorAll('.sweatDrop')),
      svgRoot = mySVG.querySelector('svg') || mySVG,
      armsGroup = svgRoot.querySelector('.arms'),
      strain = null; // { drip: timeline, puff: interval id, paused: bool }

  function dripTimeline() {
    var tl = gsap.timeline({ repeat: -1, delay: 1.5 });
    sweatDrops.forEach(function (d, i) {
      tl.fromTo(d, { y: 0, opacity: 0, scale: .4, transformOrigin: '50% 0%' },
        { duration: .4, opacity: 1, scale: 1, ease: 'power2.out' }, i * 1.4);
      tl.to(d, { duration: 1.6, y: 14, ease: 'power1.in' }, i * 1.4 + .4);
      tl.to(d, { duration: .4, opacity: 0, ease: 'power1.in' }, i * 1.4 + 1.6);
    });
    tl.to({}, { duration: 1 }); // short gap between rounds
    return tl;
  }

  // A stream of air: a few thin lines drawn from the mouth along the given
  // curves, then fading out. Inserted below the arms so covered eyes stay covered.
  function windStream(paths) {
    paths.forEach(function (d, i) {
      var el = document.createElementNS(SVG_NS, 'path');
      el.setAttribute('d', d);
      el.setAttribute('fill', 'none');
      el.setAttribute('stroke', '#7fb6d1');
      el.setAttribute('stroke-width', '1.4');
      el.setAttribute('stroke-linecap', 'round');
      svgRoot.insertBefore(el, armsGroup);
      var len = el.getTotalLength();
      gsap.set(el, { strokeDasharray: (len * .45) + ' ' + len, strokeDashoffset: len * .45, opacity: .9 });
      gsap.to(el, { duration: .5, strokeDashoffset: -len * .6, ease: 'power1.in', delay: i * .07 });
      gsap.to(el, { duration: .25, opacity: 0, delay: i * .07 + .35,
        onComplete: function () { if (el.parentNode) el.parentNode.removeChild(el); } });
    });
  }

  var BLOW_UP = ['M104 97Q116 88 119 70', 'M106 99Q121 89 124 72', 'M102 96Q111 86 112 69'],
      SIGH_DOWN = ['M100 102Q99 112 94 120', 'M102 102Q104 113 109 120', 'M98 101Q93 110 86 115'];

  function puffForehead() {
    if (!strain || strain.paused || isBlowing || reaction) return;
    mouthBG.style.display = 'none';
    mouthOutline.style.display = 'none';
    tooth.style.display = 'none';
    mouthBlowBG.style.display = 'block';
    gsap.fromTo(mouthBlowBG, { attr: { rx: 2, ry: 2 } }, { duration: .15, attr: { rx: 3.5, ry: 3 }, ease: 'power2.out' });
    // Lower lip pushed forward: mouth shifts up-right, blowing at the forehead.
    gsap.to(mouth, { duration: .15, x: 2, rotation: -12, transformOrigin: 'center center', ease: 'power2.out', yoyo: true, repeat: 1, repeatDelay: .5 });
    windStream(BLOW_UP);
    // The jagged fringe (.eyebrow) is blown up from the hairline, flutters and
    // drops back; the tuft on top lifts with it.
    gsap.timeline({ delay: .2 })
      .to(eyebrow, { duration: .18, scaleY: .45, rotation: -4, transformOrigin: '35% 0%', ease: 'power2.out' })
      .to(eyebrow, { duration: .08, scaleY: .6, yoyo: true, repeat: 3, ease: 'sine.inOut' })
      .to(eyebrow, { duration: .5, scaleY: 1, rotation: 0, ease: 'bounce.out' });
    gsap.to(hair, { duration: .15, y: -3, rotation: 4, transformOrigin: 'center bottom', ease: 'power2.out', yoyo: true, repeat: 3, delay: .2 });
    setTimeout(function () { if (!isBlowing && !reaction) restoreMouth(); }, 800);
  }

  function strainFace(on) {
    if (isCovering) return;
    gsap.to([eyeL, eyeR], { duration: .4, scaleY: on ? .7 : 1, transformOrigin: 'center center', ease: 'power2.out', overwrite: 'auto' });
    gsap.to(eyebrow, { duration: .4, y: on ? 3 : 0, scaleX: on ? .96 : 1, transformOrigin: 'center center', ease: 'power2.out', overwrite: 'auto' });
  }

  function startStrain() {
    stopStrain();
    endReaction();
    strain = { paused: false };
    strain.drip = dripTimeline();
    strain.puff = setInterval(puffForehead, 5000);
    strainFace(true);
  }

  function pauseStrain() {
    if (!strain || strain.paused) return;
    strain.paused = true;
    strain.drip.pause();
    // Wipe the sweat off: drops are shown on the brow and flicked away.
    gsap.killTweensOf(sweatDrops);
    var wipe = gsap.timeline();
    wipe.set(sweatDrops, { y: 0, x: 0, scale: 1, transformOrigin: '50% 0%' })
      .to(sweatDrops, { duration: .2, opacity: 1, stagger: .08 });
    wipe.to(sweatDrops, { duration: .45, x: 30, y: -12, rotation: 60, opacity: 0, stagger: .06, ease: 'power2.in' }, '+=.35');
    wipe.set(sweatDrops, { x: 0, y: 0, rotation: 0 });
    strainFace(false);
    // Relieved sigh: eyes close, chest rises, then a long exhale.
    if (!isCovering) {
      gsap.to([eyeL, eyeR], { duration: .3, scaleY: .1, transformOrigin: 'center center', ease: 'power2.out', delay: .9, overwrite: 'auto' });
      gsap.to([eyeL, eyeR], { duration: .4, scaleY: 1, ease: 'power2.out', delay: 2.4 });
    }
    gsap.to(mySVG, { duration: .7, y: -4, ease: 'sine.out', delay: .9 });
    gsap.to(mySVG, { duration: 1, y: 2, ease: 'sine.inOut', delay: 1.6 });
    gsap.to(mySVG, { duration: .5, y: 0, ease: 'sine.out', delay: 2.6 });
    setTimeout(function () {
      if (!strain || !strain.paused || isBlowing || reaction) return;
      mouthBG.style.display = 'none'; mouthOutline.style.display = 'none'; tooth.style.display = 'none';
      mouthBlowBG.style.display = 'block';
      gsap.fromTo(mouthBlowBG, { attr: { rx: 2, ry: 2 } }, { duration: .2, attr: { rx: 4, ry: 3.5 } });
      windStream(SIGH_DOWN);
      setTimeout(function () { if (!isBlowing && !reaction) restoreMouth(); }, 900);
    }, 1600);
  }

  function resumeStrain() {
    if (!strain || !strain.paused) return;
    strain.paused = false;
    strain.drip.restart(true);
    strainFace(true);
  }

  function stopStrain() {
    if (!strain) return;
    strain.drip.kill();
    clearInterval(strain.puff);
    strain = null;
    gsap.killTweensOf(sweatDrops);
    gsap.set(sweatDrops, { x: 0, y: 0, opacity: 0, scale: 1, rotation: 0 });
    gsap.set(eyebrow, { scaleY: 1, rotation: 0 });
    gsap.set(hair, { y: 0, rotation: 0 });
    gsap.set(mySVG, { scale: 1, y: 0 });
    gsap.set(mouth, { x: 0, rotation: 0 });
    if (!isBlowing) restoreMouth();
    strainFace(false);
  }

  var baseCoverEyes2 = coverEyes;
  coverEyes = function () { if (strain) strainFace(false); baseCoverEyes2(); };

  // "No": a quick head shake, e.g. when VCP itself was picked as the target.
  // "No": the head turns left/right with eyes closed; the circle stays put.
  // A turn is faked with parallax: features near the front (nose, mouth, eyes)
  // shift most, the face outline less and skews, the ears move the opposite way
  // and the near ear shrinks behind the head.
  // All figure parts between the background circle and the arms, wrapped once
  // into one group so the head can move as a whole.
  // Head + neck as a group that can turn on its own; the shoulders stay put.
  // Head and torso share one outline in the SVG, so the head group gets a copy of
  // it cut to the neck column, and during a shake the original hides that column.
  var headG = null, bodyEl = null;
  function svgEl(tag, attrs) {
    var el = document.createElementNS(SVG_NS, tag);
    for (var k in attrs) el.setAttribute(k, attrs[k]);
    return el;
  }
  function headGroup() {
    if (headG) return headG;
    bodyEl = svgRoot.querySelector('.body');
    var defs = svgRoot.querySelector('defs');
    // Original outline keeps only the shoulders (everything below y=121).
    var cpBody = svgEl('clipPath', { id: 'shouldersClip' });
    cpBody.appendChild(svgEl('rect', { x: 0, y: 121, width: 200, height: 79 }));
    defs.appendChild(cpBody);
    headG = svgEl('g', { 'class': 'yetiHead' });
    bodyEl.parentNode.insertBefore(headG, bodyEl.nextSibling);
    // Own head+neck shape, same outline as the original, reaching a bit into the
    // shoulders so no gap opens when the head turns.
    headG.appendChild(svgEl('path', { 'class': 'headShape', fill: '#fff', stroke: '#3A5E77', 'stroke-width': 2.5,
      'stroke-linecap': 'round', d: 'M51 130V72c0-27.6 22.4-50 50-50s50 22.4 50 50v58' }));
    while (headG.nextSibling && headG.nextSibling !== armsGroup) headG.appendChild(headG.nextSibling);
    return headG;
  }

  function shakeHead() {
    if (isBlowing) return;
    endReaction();
    var tl = gsap.timeline({ onComplete: function () { reaction = null; } });
    reaction = tl;
    var hat = svgRoot.querySelector('.xmasHat'), sweat = svgRoot.querySelector('.sweat');
    var whole = headGroup();
    bodyEl.setAttribute('clip-path', 'url(#shouldersClip)');
    function turnHead(t, d, dur, at) {
      var o = { duration: dur, ease: 'sine.inOut' };
      function at_(el, v) { if (el) t.to(el, Object.assign({}, o, v), at); }
      // A turn (yaw): head and neck slide as one solid piece over the still
      // shoulders, the features slide further across the face, the near ear hides.
      at_(whole, { x: 6 * d });
      at_(face, { x: 3 * d });
      at_(eyebrow, { x: 4 * d });
      if (!isCovering) at_([eyeL, eyeR], { x: 7 * d });
      at_(nose, { x: 9 * d });
      at_(mouth, { x: 8 * d });
      at_(chin, { x: 5 * d });
      at_(hair, { x: 3 * d });
      at_(sweat, { x: 6 * d });
      // Ears are fixed to the head: they move exactly with the head group, no own offset.
      at_([outerEarR, earHairR, outerEarL, earHairL], { x: 0, scaleX: 1 });
    }
    if (!isCovering) tl.to([eyeL, eyeR], { duration: .12, scaleY: .1, transformOrigin: 'center center', ease: 'power2.out' }, 0);
    var t0 = 0;
    [-1, 1, -1, 1].forEach(function (d) { turnHead(tl, d, .26, t0); t0 += .28; });
    turnHead(tl, 0, .26, t0);
    if (!isCovering) tl.to([eyeL, eyeR], { duration: .2, scaleY: 1, ease: 'power2.out' }, t0 + .1);
  }

  window.yetiAnimation = { coverEyes: coverEyes, uncoverEyes: uncoverEyes, resetFace: resetFace, rebind: rebind, blowText: blowText, startled: startled, cheer: cheer, shakeHead: shakeHead,
    startStrain: startStrain, pauseStrain: pauseStrain, resumeStrain: resumeStrain, stopStrain: stopStrain };
})();

(function () {
  var orbit = document.getElementById('countdownOrbit');
  var orbitProgress = document.getElementById('orbitProgress');
  var secondsBadge = document.getElementById('countdownSeconds');
  var circumference = 2 * Math.PI * 65;

  orbitProgress.style.strokeDasharray = circumference;

  var timer = null;
  var remaining = 0;
  var total = 0;
  var onExpired = null;

  function updateOrbit() {
    var fraction = remaining / total;
    var offset = circumference * (1 - fraction);
    orbitProgress.style.strokeDashoffset = offset;
    secondsBadge.textContent = remaining + 's';

    orbitProgress.classList.remove('warn', 'danger');
    secondsBadge.classList.remove('warn', 'danger');

    if (fraction <= 0.2) {
      orbitProgress.classList.add('danger');
      secondsBadge.classList.add('danger');
    } else if (fraction <= 0.4) {
      orbitProgress.classList.add('warn');
      secondsBadge.classList.add('warn');
    }
  }

  function startCountdown(seconds) {
    clearInterval(timer);
    total = seconds;
    remaining = total;

    orbit.classList.add('active');
    secondsBadge.classList.add('active');

    orbitProgress.style.transition = 'none';
    updateOrbit();

    requestAnimationFrame(function () {
      requestAnimationFrame(function () {
        orbitProgress.style.transition = 'stroke-dashoffset 1s linear, stroke 0.5s';
      });
    });

    timer = setInterval(function () {
      remaining--;
      updateOrbit();
      if (remaining <= 0) {
        clearInterval(timer);
        timer = null;
        orbit.classList.remove('active');
        secondsBadge.classList.remove('active', 'warn', 'danger');
        if (onExpired) onExpired();
      }
    }, 1000);
  }

  function resetCountdown(seconds) {
    if (timer == null) return;
    clearInterval(timer);
    startCountdown(seconds || total);
  }

  function stopCountdown() {
    clearInterval(timer);
    timer = null;
    orbit.classList.remove('active');
    secondsBadge.classList.remove('active', 'warn', 'danger');
    orbitProgress.classList.remove('warn', 'danger');
  }

  function isRunning() { return timer != null; }

  window.yetiCountdown = {
    startCountdown: startCountdown,
    resetCountdown: resetCountdown,
    stopCountdown: stopCountdown,
    isRunning: isRunning,
    set onCountdownExpired(fn) { onExpired = fn; },
    get onCountdownExpired() { return onExpired; }
  };
})();

// ── Christmas season: Santa hat and falling snow from 1 Dec to 6 Jan ──
(function () {
  var d = new Date(), m = d.getMonth(), day = d.getDate();
  if (!(m === 11 || (m === 0 && day <= 6))) return;
  document.body.classList.add('xmas');
  for (var i = 0; i < 18; i++) {
    var f = document.createElement('div');
    f.className = 'snowflake';
    f.textContent = '❄';
    f.style.left = (Math.random() * 100) + 'vw';
    f.style.fontSize = (8 + Math.random() * 8) + 'px';
    f.style.opacity = (0.5 + Math.random() * 0.5).toFixed(2);
    f.style.animationDuration = (7 + Math.random() * 7) + 's';
    f.style.animationDelay = -(Math.random() * 14) + 's';
    document.body.appendChild(f);
  }
})();
