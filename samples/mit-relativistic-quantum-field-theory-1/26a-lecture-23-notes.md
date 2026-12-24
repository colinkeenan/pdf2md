<!-- pdf2md:added -->
[← Lecture 22 Notes](25a-lecture-22-notes.md) · [Contents](00-contents.md) · [Lecture 23: transcript](26-lecture-23-cross-section-and-decay-rate.md) · [Lecture 24 Notes →](27a-lecture-24-notes.md)

---

# Lecture 23 Notes

<sup>Lecture 23 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=BOf_ZcJk-GU), the text between them is rewritten from the [transcript](26-lecture-23-cross-section-and-decay-rate.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-23-may-3-2023"></a>Lecture 23 (May 3, 2023)

_Derivation of the relativistic cross section, the center of mass frame and its kinematics, 2 → 2 scattering, the decay rate, averaging and summing over polarizations._

<a id="s-23-1"></a>

## 23.1 Recap: What We Want to Define

<sup>[▶ 0:10](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=10s)</sup>

At the end of the last lecture we began to discuss the relativistic generalization of the cross section $`d\sigma_{\alpha \to \beta}`$ from an initial state $`\alpha`$ to a final state $`\beta`$. We make three requirements.

**(1)** For most physical processes the initial state consists of two particles, which scatter; the final state can have an arbitrary number of particles:

<a id="eq-23.1"></a>

```math
\underbrace{1 + 2}_{\alpha} \; \to \; \underbrace{\cdots \cdots}_{\beta} . \qquad \text{(23.1)}
```

**(2)** $`d\sigma_{\alpha \to \beta}`$ is Lorentz invariant, since a probability should not depend on the frame, and it is symmetric under $`1 \leftrightarrow 2`$.

**(3)** To make the connection with the nonrelativistic story, we start in the rest frame of particle 2 (one can always go there). In that frame we define

<a id="eq-23.2"></a>

```math
d\sigma_{\alpha \to \beta} = \frac{\dfrac{d P_{\alpha \to \beta}}{d t}}{\left( \dfrac{d N_{1}}{d t \, d A} \right)_{\text{in}}} , \qquad \text{(23.2)}
```

where $`d P_{\alpha \to \beta} / d t`$ is the probability per unit time for $`\alpha \to \beta`$, and $`( d N_{1} / d t \, d A )_{\text{in}}`$ is the incident flux of particle 1. This is the natural generalization of the nonrelativistic definition.

The strategy: first work out [(23.2)](#eq-23.2) in the rest frame of 2; then use the requirements of Lorentz invariance and symmetry in 1 and 2 to write it in a general frame.

<a id="s-23-2"></a>

## 23.2 The Transition Probability

<sup>[▶ 4:27](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=267s)</sup>

By definition, the probability from $`\alpha`$ to $`\beta`$ is the square of the transition amplitude, divided by the norms of the two states:

<a id="eq-23.3"></a>

```math
P_{\alpha \to \beta} = \frac{| \langle \beta , + \infty | \alpha , - \infty \rangle |^{2}}{\langle \beta | \beta \rangle \langle \alpha | \alpha \rangle} . \qquad \text{(23.3)}
```

The numerator was defined before, in terms of the scattering amplitude $`M_{\alpha \to \beta}`$:

<a id="eq-23.4"></a>

```math
\langle \beta , + \infty | \alpha , - \infty \rangle = ( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) \, M_{\alpha \to \beta} , \qquad \text{(23.4)}
```

where $`P_{\alpha}`$ and $`P_{\beta}`$ are the total momenta of the initial and final states. This was essentially our definition of the scattering amplitude.

We need the denominator because in practice we describe free particles in the plane-wave basis. Plane waves are not normalizable; they are normalized only to a delta function, so their norm is not $`1`$ and we have to keep it.

Squaring [(23.4)](#eq-23.4),

<a id="eq-23.5"></a>

```math
| \langle \beta , + \infty | \alpha , - \infty \rangle |^{2} = | ( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) |^{2} \, | M_{\alpha \to \beta} |^{2} . \qquad \text{(23.5)}
```

In the square of the delta function we keep one copy as it is; in the other we may set $`P_{\alpha} = P_{\beta}`$, because the first copy already enforces it:

<a id="eq-23.6"></a>

```math
\left( ( 2 \pi )^{4} \delta^{( 4 )} ( \cdots ) \right)^{2} = ( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) \, ( 2 \pi )^{4} \delta^{( 4 )} ( 0 ) = ( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) \, V T . \qquad \text{(23.6)}
```

We have seen this object before: the delta function at zero in momentum space is the total spacetime volume,

<a id="eq-23.7"></a>

```math
( 2 \pi )^{4} \delta^{( 4 )} ( 0 ) = \int d^{4} x \; e^{i k \cdot x} \Big|_{k = 0} = V T , \qquad \text{(23.7)}
```

with $`V`$ the spatial volume and $`T`$ the time period. Physically, $`T`$ can be interpreted as the duration of the experiment, since only that part is relevant.

From the questions: the $`\pm \infty`$ in the states refer to time. These are Heisenberg states: at $`t = - \infty`$ we have the free-particle state described by $`\alpha`$, and at $`t = + \infty`$ the free-particle state $`\beta`$.

**23.2.1 The Norms of the States**

<sup>[▶ 10:17](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=617s)</sup>

For scalar particles of momenta $`p_{1}`$ and $`p_{2}`$ the initial state is specified by the two momenta (with spin there would also be polarizations):

<a id="eq-23.8"></a>

```math
| \alpha \rangle = | p_{1} , p_{2} \rangle , \qquad | p \rangle = \sqrt{2 \omega_{\vec{p}}} \, a_{\vec{p}}^{\dagger} | 0 \rangle . \qquad \text{(23.8)}
```

A single-particle state is normalized as

<a id="eq-23.9"></a>

```math
\langle p | p' \rangle = ( 2 \pi )^{3} \, 2 p^{0} \, \delta^{( 3 )} ( \vec{p} - \vec{p}' ) , \qquad \langle p | p \rangle = 2 p^{0} V . \qquad \text{(23.9)}
```

The initial and final states are on-shell, so $`p^{0}`$ is a function of $`\vec{p}`$. For the norm of $`| p \rangle`$ with itself we meet $`( 2 \pi )^{3} \delta^{( 3 )} ( 0 )`$ in spatial momentum, which for the same reason as [(4.15)](07a-lecture-4-notes.md#eq-4.15) is the spatial volume $`V`$.

Applying this to $`\alpha = \{ p_{1} , p_{2} \}`$ and $`\beta = \{ k_{1} , \ldots , k_{n} \}`$, where $`n`$ can be any integer,

<a id="eq-23.10"></a>

```math
\langle \alpha | \alpha \rangle = ( 2 E_{1} V ) ( 2 E_{2} V ) , \qquad E_{1} = p_{1}^{0} , \quad E_{2} = p_{2}^{0} , \qquad \text{(23.10)}
```

<a id="eq-23.11"></a>

```math
\langle \beta | \beta \rangle = \prod_{j = 1}^{n} \left( 2 k_{j}^{0} V \right) , \qquad k_{j}^{0} = \sqrt{\vec{k}_{j}^{2} + m_{j}^{2}} . \qquad \text{(23.11)}
```

The final particles are allowed to have different masses $`m_{j}`$, and likewise the two initial ones.

**23.2.2 The Probability per Unit Time**

<sup>[▶ 14:23](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=863s)</sup>

The probability per unit time is the probability divided by the total duration $`T`$ of the process:

<a id="eq-23.12"></a>

```math
\frac{d P_{\alpha \to \beta}}{d t} = \frac{P_{\alpha \to \beta}}{T} . \qquad \text{(23.12)}
```

Why can a derivative simply be replaced by a division by $`T`$? Because of time translation symmetry: the probability per unit time should be independent of time, so the probability over a duration $`T`$ is the rate multiplied by $`T`$. For this to make sense $`P_{\alpha \to \beta}`$ must of course be small, or multiplying by $`T`$ would give a number greater than $`1`$.

This is good, because the delta function [(23.6)](#eq-23.6) supplies a factor $`T`$, which now cancels. Collecting [(23.3)](#eq-23.3)–[(23.11)](#eq-23.11),

<a id="eq-23.13"></a>

```math
\frac{d P_{\alpha \to \beta}}{d t} = \frac{( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) \, | M_{\alpha \to \beta} |^{2} \, V}{4 E_{1} E_{2} V^{2} \displaystyle \prod_{j = 1}^{n} \left( 2 k_{j}^{0} V \right)} . \qquad (*) \qquad \text{(23.13)}
```

From the questions: $`V`$ is not the volume of the detector. In computing the S-matrix we always assume that we wait a long time, so that the initial and final states are free, and the detectors are put very far away. $`V`$ is essentially the volume in which the experiment happens. All these factors of $`V`$ look unpleasant, but they will go away. That is a rule of physics: in intermediate steps one may see many unpleasant things, but if one is doing the right thing they all go away in the end.

**23.2.3 Finite Resolution of the Detectors**

<sup>[▶ 19:25](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=1165s)</sup>

[(23.13)](#eq-23.13) is not the probability we actually measure: it assumes that the final particles have the precise momenta $`\vec{k}_{1} , \ldots , \vec{k}_{n}`$. In real experiments detectors have finite resolutions. When we say that particle 1 has momentum $`\vec{k}_{1}`$, we mean that it is within some $`d \vec{k}_{1}`$ around $`\vec{k}_{1}`$; particle 2 within $`d \vec{k}_{2}`$ around $`\vec{k}_{2}`$; …; particle $`n`$ within $`d \vec{k}_{n}`$ around $`\vec{k}_{n}`$. We must therefore multiply [(23.13)](#eq-23.13) by the number of states in each of these momentum-space volumes. What the experiment measures is

<a id="eq-23.14"></a>

```math
\frac{d P_{\alpha \to \beta}}{d t} = ( * ) \cdot \prod_{j = 1}^{n} \left( \frac{d^{3} \vec{k}_{j}}{( 2 \pi )^{3}} V \right) . \qquad \text{(23.14)}
```

The factor $`V / ( 2 \pi )^{3}`$ is the density of states: if we put the system in a box, the momenta are quantized, and each state occupies a volume $`( 2 \pi )^{3} / V`$ in momentum space.

Now count the factors of $`V`$. One $`V`$ upstairs cancels one of the $`V^{2}`$ downstairs; the $`V`$ in each factor of the product in [(23.14)](#eq-23.14) cancels the $`V`$ in the corresponding factor $`2 k_{j}^{0} V`$. A single $`V`$ is left downstairs:

<a id="eq-23.15"></a>

```math
\frac{d P_{\alpha \to \beta}}{d t} = \frac{| M_{\alpha \to \beta} |^{2}}{4 E_{1} E_{2} V} \, d\mu , \qquad d\mu \equiv ( 2 \pi )^{4} \delta^{( 4 )} ( P_{\alpha} - P_{\beta} ) \prod_{j = 1}^{n} \frac{d^{3} \vec{k}_{j}}{( 2 \pi )^{3}} \frac{1}{2 k_{j}^{0}} . \qquad \text{(23.15)}
```

The reason for grouping everything else into $`d\mu`$ is that **$`d\mu`$ is a Lorentz-invariant measure**: the delta function is Lorentz invariant, and so is each combination $`d^{3} \vec{k} / 2 k^{0}`$, as you showed on essentially your first day of QFT, in [problem set 1](39-problem-set-1.md).

<a id="s-23-3"></a>

## 23.3 The Flux and the Lorentz-Invariant Cross Section

<sup>[▶ 26:50](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=1610s)</sup>

$`d\mu`$ is Lorentz invariant, but $`4 E_{1} E_{2} V`$ is not. We still have to divide by the flux. In the rest frame of 2, the flux of particle 1, the number of particles per unit time per unit area, is the density times the velocity:

<a id="eq-23.16"></a>

```math
\text{flux of particle 1} = n_{1} \, v_{1} , \qquad n_{1} = \frac{1}{V} . \qquad \text{(23.16)}
```

The density of particles times the distance traveled per unit time gives the number crossing a unit area per unit time. The density is $`1 / V`$ because in this experiment there is only one particle 1. Dividing [(23.15)](#eq-23.15) by the flux, the last volume cancels:

<a id="eq-23.17"></a>

```math
d\sigma_{\alpha \to \beta} = \frac{d P / d t}{\text{flux}_{1}} = \frac{| M_{\alpha \to \beta} |^{2} \, d\mu}{4 E_{1} E_{2} v_{1}} \qquad \text{(rest frame of 2)} . \qquad \text{(23.17)}
```

The velocity $`v_{1}`$ can also be interpreted as the relative velocity of 1 and 2.

From the questions: the cancellation of the factors $`1 / V`$ can also be understood by using, instead of a plane wave, a narrow wave packet centered at $`\vec{k}_{1}`$. With wave packets one gets rid of one $`V`$ upstairs and one downstairs; it is the same idea.

**23.3.1 A Lorentz-Invariant Form**

<sup>[▶ 31:50](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=1910s)</sup>

The denominator of [(23.17)](#eq-23.17) is neither manifestly Lorentz invariant nor symmetric in 1 and 2. We look for an object $`\Sigma`$ that is (i) Lorentz invariant, (ii) symmetric under $`1 \leftrightarrow 2`$, and (iii) in the rest frame of 2 reduces to

<a id="eq-23.18"></a>

```math
\Sigma = E_{1} E_{2} v_{1} . \qquad \text{(23.18)}
```

If we can find it, we are done. A little trial and error gives the answer, which is very simple; one could almost guess it:

<a id="eq-23.19"></a>

```math
\Sigma = \sqrt{( p_{1} \cdot p_{2} )^{2} - m_{1}^{2} m_{2}^{2}} , \qquad \text{(23.19)}
```

where $`m_{1}`$ and $`m_{2}`$ are the masses of particles 1 and 2. It obviously satisfies (i) and (ii); checking (iii) is an easy exercise: go to the rest frame of 2. (It could have been on your problem set.) The final answer for the cross section of a $`2 \to n`$ process is

<a id="eq-23.20"></a>

```math
d\sigma_{\alpha \to \beta} = \frac{| M_{\alpha \to \beta} |^{2}}{4 \Sigma} \, d\mu . \qquad \text{(23.20)}
```

It is manifestly Lorentz invariant, and manifestly symmetric in 1 and 2, since $`\Sigma`$ is. This is a very beautiful formula: we went through a lot of trouble, with many factors of $`V`$ and $`T`$, but in the end the answer is very simple.

<a id="s-23-4"></a>

## 23.4 Some Kinematics

<sup>[▶ 36:37](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=2197s)</sup>

With two initial particles it is convenient to introduce the center of mass energy of the whole system,

<a id="eq-23.21"></a>

```math
s = - ( p_{1} + p_{2} )^{2} . \qquad \text{(23.21)}
```

(Small $`s`$; capital $`S`$ is reserved for the action.) $`p_{1} + p_{2}`$ is the total momentum of the initial state, and by momentum conservation also of the final state. $`\sqrt{s}`$ is the invariant mass, the "effective" mass of the whole system: particles 1 and 2 and also the final state.

$`\Sigma`$ can be written in terms of $`s`$. Since $`p_{1}^{2} = - m_{1}^{2}`$ and $`p_{2}^{2} = - m_{2}^{2}`$,

<a id="eq-23.22"></a>

```math
p_{1} \cdot p_{2} = \frac{1}{2} \left( ( p_{1} + p_{2} )^{2} - p_{1}^{2} - p_{2}^{2} \right) = - \frac{1}{2} \left( s - m_{1}^{2} - m_{2}^{2} \right) , \qquad \text{(23.22)}
```

and so

<a id="eq-23.23"></a>

```math
\Sigma = \frac{1}{2} \sqrt{s^{2} - 2 s ( m_{1}^{2} + m_{2}^{2} ) + ( m_{1}^{2} - m_{2}^{2} )^{2}} . \qquad \text{(23.23)}
```

The whole kinematic factor is a function of $`s`$ alone.

**23.4.1 The Center of Mass Frame**

<sup>[▶ 41:01](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=2461s)</sup>

[(23.20)](#eq-23.20) can be used in any frame, but depending on the question the expression is simpler in some frames than in others. One of the most frequently used is the center of mass frame, in which the center of mass of the system does not move: the total momentum vanishes,

<a id="eq-23.24"></a>

```math
\vec{P}_{\text{tot}} = \vec{p}_{1} + \vec{p}_{2} = 0 , \qquad \vec{p}_{1} = - \vec{p}_{2} = \vec{p}_{\text{cm}} . \qquad \text{(23.24)}
```

$`\vec{p}_{\text{cm}}`$ is the center of mass momentum. It can be expressed in terms of $`s`$: with no spatial part, $`s = ( E_{1} + E_{2} )^{2}`$, so

<a id="eq-23.25"></a>

```math
E_{1} + E_{2} = \sqrt{s} \quad \Rightarrow \quad \sqrt{\vec{p}_{\text{cm}}^{\, 2} + m_{1}^{2}} + \sqrt{\vec{p}_{\text{cm}}^{\, 2} + m_{2}^{2}} = \sqrt{s} . \qquad \text{(23.25)}
```

This is a middle-school equation, and its solution turns out to be very simple:

<a id="eq-23.26"></a>

```math
| \vec{p}_{\text{cm}} | = \frac{\Sigma}{\sqrt{s}} , \qquad \text{or} \qquad \Sigma = | \vec{p}_{\text{cm}} | \sqrt{s} . \qquad \text{(23.26)}
```

In the center of mass frame the cross section therefore takes the simple form

<a id="eq-23.27"></a>

```math
d\sigma = \frac{| M |^{2} \, d\mu}{4 \, | \vec{p}_{\text{cm}} | \sqrt{s}} , \qquad \text{(23.27)}
```

where the subscript $`\alpha \to \beta`$ is understood.

<a id="s-23-5"></a>

## 23.5 2 → 2 Scattering

<sup>[▶ 44:53](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=2693s)</sup>

Most of the questions we are interested in, as you will see next lecture, are $`2 \to 2`$ scatterings: the final state also contains only two particles. Two particles of momenta $`p_{1}`$, $`p_{2}`$ come in, interact, and two particles of momenta $`k_{1}`$, $`k_{2}`$ go out. Then $`d\mu`$ can be simplified further. Explicitly,

<a id="eq-23.28"></a>

```math
d\mu = ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + p_{2} - k_{1} - k_{2} ) \, \frac{d^{3} \vec{k}_{1}}{( 2 \pi )^{3}} \frac{1}{2 E_{1}'} \, \frac{d^{3} \vec{k}_{2}}{( 2 \pi )^{3}} \frac{1}{2 E_{2}'} , \qquad \text{(23.28)}
```

where $`E_{1}' = k_{1}^{0}`$ and $`E_{2}' = k_{2}^{0}`$ are the energies of the final particles, and $`m_{1}'`$, $`m_{2}'`$ their masses.

**23.5.1 The Mandelstam Variables**

<sup>[▶ 48:09](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=2889s)</sup>

Before simplifying, we introduce some notation, which many of you may have seen. One often introduces

<a id="eq-23.29"></a>

```math
\begin{aligned} t &\equiv - ( p_{1} - k_{1} )^{2} = - ( p_{2} - k_{2} )^{2} , \\ u &\equiv - ( p_{1} - k_{2} )^{2} = - ( p_{2} - k_{1} )^{2} , \\ s &\equiv - ( p_{1} + p_{2} )^{2} = - ( k_{1} + k_{2} )^{2} , \end{aligned} \qquad \text{(23.29)}
```

where the second form of each follows from momentum conservation. These are obviously Lorentz invariant, and any Lorentz invariant one can build from $`p_{1}`$, $`p_{2}`$, $`k_{1}`$, $`k_{2}`$ can be expressed in terms of $`s`$, $`t`$, $`u`$. They are not independent: with momentum conservation there are only two independent Lorentz invariants, and (an exercise for you)

<a id="eq-23.30"></a>

```math
s + t + u = m_{1}^{2} + m_{2}^{2} + m_{1}^{\prime 2} + m_{2}^{\prime 2} . \qquad \text{(23.30)}
```

If you know two of them, you know the third.

> [!NOTE]
> **Note by Claude.** In the line for $`u`$, the sign in front of $`( p_{2} - k_{1} )^{2}`$ is not clear on the board: it looks like a $`+`$ with a stroke over it. It must be $`-`$, since $`p_{1} - k_{2} = k_{1} - p_{2}`$ by momentum conservation, and with $`-`$ the sum [(23.30)](#eq-23.30) comes out: $`s + t + u = - ( p_{1}^{2} + p_{2}^{2} + k_{1}^{2} + k_{2}^{2} )`$, and each $`p^{2} = - m^{2}`$.

From the questions: Feynman diagrams can be conveniently expressed in terms of $`s`$, $`t`$, $`u`$, as we will see next lecture and in the homework.

**23.5.2 The Measure in the Center of Mass Frame**

<sup>[▶ 51:50](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=3110s)</sup>

In the center of mass frame $`2 \to 2`$ scattering is particularly simple. The incoming particles have opposite spatial momenta, $`\vec{p}_{\text{cm}}`$ and $`- \vec{p}_{\text{cm}}`$, along a line; the outgoing particles must also have opposite momenta, $`\vec{k}_{\text{cm}}`$ and $`- \vec{k}_{\text{cm}}`$, along another line at some angle to it, because the total spatial momentum is zero. For simplicity we write $`\vec{k}_{\text{cm}} = \vec{k}`$.

We only outline the steps. The factor $`( 2 \pi )^{4}`$ and the two factors $`( 2 \pi )^{3}`$ leave $`1 / ( 2 \pi )^{2}`$; the spatial delta function sets $`\vec{k}_{2} = - \vec{k}_{1}`$ and removes one of the $`d^{3} \vec{k}`$; the energy delta function remains:

<a id="eq-23.31"></a>

```math
d\mu = \frac{1}{( 2 \pi )^{2}} \frac{1}{4 E_{1}' E_{2}'} \, \delta ( E_{1}' + E_{2}' - \sqrt{s} ) \, d^{3} \vec{k} . \qquad \text{(23.31)}
```

We decompose $`\vec{k}`$ into its magnitude and the solid angle in the center of mass frame, and both energies are functions of the magnitude $`k = | \vec{k} |`$:

<a id="eq-23.32"></a>

```math
d^{3} \vec{k} = d k \, k^{2} \, d\Omega_{\text{cm}} , \qquad E_{1}' = \sqrt{\vec{k}^{2} + m_{1}^{\prime 2}} , \qquad E_{2}' = \sqrt{\vec{k}^{2} + m_{2}^{\prime 2}} . \qquad \text{(23.32)}
```

The remaining delta function can then be done in the integral over $`k`$, and the result is very simple:

<a id="eq-23.33"></a>

```math
d\mu = \frac{k_{\text{cm}}}{16 \pi^{2} \sqrt{s}} \, d\Omega_{\text{cm}} , \qquad \text{(23.33)}
```

where $`k_{\text{cm}}`$ is the solution of

<a id="eq-23.34"></a>

```math
E_{1}' + E_{2}' = \sqrt{s} . \qquad \text{(23.34)}
```

Again everything is expressed in terms of $`s`$.

> [!NOTE]
> **Note by Claude.** The step skipped on the board: $`\frac{d}{dk} ( E_{1}' + E_{2}' ) = \frac{k}{E_{1}'} + \frac{k}{E_{2}'} = \frac{k ( E_{1}' + E_{2}' )}{E_{1}' E_{2}'}`$, which is $`k \sqrt{s} / E_{1}' E_{2}'`$ where the delta function fires. So $`\int d k \, k^{2} \, \delta ( E_{1}' + E_{2}' - \sqrt{s} ) = k_{\text{cm}}^{2} \, E_{1}' E_{2}' / ( k_{\text{cm}} \sqrt{s} )`$, and the factor $`E_{1}' E_{2}'`$ cancels the one in [(23.31)](#eq-23.31), leaving $`k_{\text{cm}} / ( 4 ( 2 \pi )^{2} \sqrt{s} ) = k_{\text{cm}} / ( 16 \pi^{2} \sqrt{s} )`$.

From the questions: we may evaluate the delta functions without writing the integral sign because the measure is always integrated over some finite range of $`\vec{k}`$ (the detector resolution). However wide that range, $`d\mu`$ is nonzero only where momentum conservation is satisfied, so the delta functions can always be taken care of.

**23.5.3 The Differential Cross Section**

<sup>[▶ 59:26](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=3566s)</sup>

Combining [(23.27)](#eq-23.27) and [(23.33)](#eq-23.33), the differential cross section for $`2 \to 2`$ scattering in the center of mass frame is

<a id="eq-23.35"></a>

```math
\frac{d\sigma}{d\Omega_{\text{cm}}} = \frac{| M_{\alpha \to \beta} |^{2}}{64 \pi^{2} s} \, \frac{k_{\text{cm}}}{p_{\text{cm}}} . \qquad \text{(23.35)}
```

$`p_{\text{cm}}`$ and $`k_{\text{cm}}`$ are given by the same equation, [(23.25)](#eq-23.25), with $`m_{1}`$, $`m_{2}`$ replaced by $`m_{1}'`$, $`m_{2}'`$ for $`k_{\text{cm}}`$. We will use this expression later. It concludes the discussion of the cross section; we had to go through it, because this is the kind of quantity we compare with experiments. The total cross section is obtained by integrating [(23.35)](#eq-23.35) over all solid angles.

<a id="s-23-6"></a>

## 23.6 The Decay Rate

<sup>[▶ 1:01:57](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=3717s)</sup>

We have taken the initial state to have two particles, because one does not normally do scattering with more than two. But another situation often occurs: an initial state with only one particle. Then the process is a decay. If a particle is unstable, it decays, and for many physical situations it is very important to calculate the decay rate. Consider

<a id="eq-23.36"></a>

```math
p_{1} \to k_{1} + \cdots + k_{n} , \qquad d\Gamma_{\alpha \to \beta} = \frac{d P_{\alpha \to \beta}}{d t} . \qquad \text{(23.36)}
```

The final state $`\beta`$ is as before; only $`\alpha`$ now has one particle. The decay rate is much simpler to define: it is just $`d P_{\alpha \to \beta} / d t`$, with no division by a flux. Here $`d P_{\alpha \to \beta}`$ is the probability of $`p_{1}`$ decaying into $`n`$ final particles with one in $`d^{3} \vec{k}_{1}`$ around $`\vec{k}_{1}`$, one in $`d^{3} \vec{k}_{2}`$ around $`\vec{k}_{2}`$, …, one in $`d^{3} \vec{k}_{n}`$ around $`\vec{k}_{n}`$; the resolution factors are already included:

<a id="eq-23.37"></a>

```math
d P_{\alpha \to \beta} = \frac{| \langle \beta , + \infty | \alpha , - \infty \rangle |^{2}}{\langle \beta | \beta \rangle \langle \alpha | \alpha \rangle} \prod_{j = 1}^{n} \left( \frac{d^{3} \vec{k}_{j}}{( 2 \pi )^{3}} V \right) , \qquad \langle \alpha | \alpha \rangle = 2 E_{1} V . \qquad \text{(23.37)}
```

Everything else is the same, and repeating the previous analysis (which we do not repeat) gives

<a id="eq-23.38"></a>

```math
d\Gamma_{\alpha \to \beta} = \frac{d P_{\alpha \to \beta}}{T} = \frac{1}{2 E_{1}} \, | M_{\alpha \to \beta} |^{2} \, d\mu , \qquad \text{(23.38)}
```

with $`d\mu`$ defined as in [(23.15)](#eq-23.15). This is the final answer for the decay. (It is also stated in [problem set 12](61-problem-set-12.md), whose first problem is a decay rate.)

The total decay rate is found by summing over all possible final states $`\beta`$ and integrating over all momenta, and the lifetime of the particle is its inverse:

<a id="eq-23.39"></a>

```math
\Gamma = \sum_{\beta} \int d\Gamma_{\alpha \to \beta} , \qquad \tau = \frac{1}{\Gamma} . \qquad \text{(23.39)}
```

One difference from the cross section: the cross section is Lorentz invariant, but the decay rate is not. It depends on the frame of the particle, through the factor $`1 / 2 E_{1}`$. The rest frame of the particle corresponds to $`E_{1} = m_{1}`$, and there

<a id="eq-23.40"></a>

```math
\tau_{\text{rest}} < \tau . \qquad \text{(23.40)}
```

Because of time dilation, a particle in any moving frame decays more slowly: moving particles have a longer lifetime. This makes perfect sense.

> [!NOTE]
> **Note by Claude.** In the lecture the spoken words are that "the rest frame decay rate is the smallest" and that in moving frames "the decay rate becomes faster". That is a slip of the tongue; the board, [(23.40)](#eq-23.40), and the lecturer's next sentence (moving particles live longer) say the opposite, as the text does. By [(23.38)](#eq-23.38), with $`| M |^{2}`$ and $`d\mu`$ Lorentz invariant, $`\Gamma = \Gamma_{\text{rest}} \, m_{1} / E_{1}`$: the decay rate is largest in the rest frame.

From the questions: we never know for certain that the sum over $`\beta`$ includes every final state. We observe what the decay products are, and the theory predicts the possible decays, but in a real experiment there may always be particles we do not know, or hidden interactions.

<a id="s-23-7"></a>

## 23.7 Some Elementary Processes

<sup>[▶ 1:10:04](https://www.youtube.com/watch?v=BOf_ZcJk-GU&t=4204s)</sup>

This concludes the discussion of the cross section and the decay rate, and we can now study some processes (Section 6.3 of the course, "Some elementary processes"). With ten minutes left we only start. In general we consider $`2 \to 2`$ scattering, for which we have the formula [(23.35)](#eq-23.35).

One remark. For particles with spin (spin $`\tfrac{1}{2}`$: electrons, protons, …; spin 1: photons), the amplitude $`M_{\alpha \to \beta}`$ depends on the polarizations of the initial and final particles. In most experiments:

- the initial beams are unpolarized (it is sometimes not easy to make a polarized beam); unpolarized means an incoherent superposition of all possible polarizations;
- the spin polarizations of the final states are not detected. Detecting the polarization of a particle is difficult; for a newly observed particle it is not even easy to tell whether it is a boson or a fermion, and measuring its specific polarization is harder still.

So, to compare with experiment, we should **sum over the polarizations of the final states, and average over those of the initial states**. For the final states we sum, because all possibilities count; for the initial states all polarizations contribute, so we average.

An example, and a very important process in QED, is the annihilation of a particle and its antiparticle into a photon, which then splits into another particle and antiparticle:

<a id="eq-23.41"></a>

```math
a + \bar{a} \to b + \bar{b} , \qquad \text{e.g.} \quad e^{-} + e^{+} \to \mu^{-} + \mu^{+} , \quad \to q + \bar{q} , \quad \ldots \qquad \text{(23.41)}
```

![Figure 23.1](images/notes-lec23-fig1.svg)

_Figure 23.1: The annihilation $`a + \bar{a} \to b + \bar{b}`$ through a photon (wavy line); the incoming $`a`$ and $`\bar{a}`$ carry $`( p_{1} , r_{1} )`$ and $`( p_{2} , \bar{r}_{2} )`$, the outgoing $`b`$ and $`\bar{b}`$ carry $`( k_{1} , s_{1} )`$ and $`( k_{2} , \bar{s}_{2} )`$ (board at ▶ 1:19:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:19:00](images/notes-lec23-fig1.png)

</details>

This is the pair creation of $`b`$ and $`\bar{b}`$ by colliding $`a`$ with its antiparticle. In real life, colliding electrons and positrons can create many particles: muons and antimuons, quarks and antiquarks, and so on. This is one of the most important ways to discover new particles; many were discovered this way.

In all these cases both the initial and the final particles are fermions, so their polarizations must be specified: $`r_{1}`$, $`\bar{r}_{2}`$ for the incoming particles and $`s_{1}`$, $`\bar{s}_{2}`$ for the outgoing ones, as in Figure 23.1. For the unpolarized process we average over $`r_{1}`$ and $`r_{2}`$ and sum over $`s_{1}`$ and $`s_{2}`$:

<a id="eq-23.42"></a>

```math
\frac{1}{2} \sum_{r_{1}} \frac{1}{2} \sum_{r_{2}} \sum_{s_{1}} \sum_{s_{2}} | M |^{2} = \frac{1}{4} \sum_{\text{spin}} | M |^{2} . \qquad \text{(23.42)}
```

This is the quantity to compare with experiments. Next time we write it down explicitly for this kind of process.

---

[← Lecture 22 Notes](25a-lecture-22-notes.md) · [Contents](00-contents.md) · [Lecture 23: transcript](26-lecture-23-cross-section-and-decay-rate.md) · [Lecture 24 Notes →](27a-lecture-24-notes.md)
