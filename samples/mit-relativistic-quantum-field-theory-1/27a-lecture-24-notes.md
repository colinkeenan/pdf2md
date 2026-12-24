<!-- pdf2md:added -->
[← Lecture 23 Notes](26a-lecture-23-notes.md) · [Contents](00-contents.md) · [Lecture 24: transcript](27-lecture-24-elementary-processes-in-qed-i.md) · [Lecture 25 Notes →](28a-lecture-25-notes.md)

---

# Lecture 24 Notes

<sup>Lecture 24 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=tkglOK3ZEsI), the text between them is rewritten from the [transcript](27-lecture-24-elementary-processes-in-qed-i.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-24-may-8-2023"></a>Lecture 24 (May 8, 2023)

_Elementary processes in QED: the unpolarized cross section of electron-positron annihilation into a pair of other particles, trace techniques, the production of muon pairs and of hadrons, the ratio R and the three colors of quarks, a first look at crossing symmetry._

<a id="s-24-1"></a>

## 24.1 Electron-Positron Annihilation as a Discovery Machine

<sup>[▶ 0:10](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=10s)</sup>

Last time we started to talk about the process in which an electron and a positron scatter, annihilate, and create some other particles,

<a id="eq-24.1"></a>

```math
e^{+} + e^{-} \to b + \bar{b} , \qquad \text{(24.1)}
```

where $`b`$ and $`\bar{b}`$ are a particle and its antiparticle, which can be of different kinds. With time going up, the Feynman diagram has the electron and the positron coming in at the bottom, annihilating into a photon, and the photon creating $`b`$ and $`\bar{b}`$ at the top ([Figure 24.1](#s-24-2) below).

Such a process is very important for discovering new particles. Two examples:

- In 1974–1976 at SLAC (the Stanford Linear Accelerator Center), which has an electron-positron collider, the $`\tau`$ was discovered, in $`e^{+} e^{-} \to \tau^{+} \tau^{-}`$. Its mass is $`m_{\tau} = 1.8 \text{ GeV}`$, so the pair can be created once the total energy is greater than twice $`1.8 \text{ GeV}`$.
- In 1974, again at SLAC, $`e^{+} e^{-} \to c + \bar{c}`$, where $`c`$ is the charm quark. What was observed is the bound state of $`c`$ and $`\bar{c}`$, called the $`J / \psi`$, with $`m_{J / \psi} = 3.1 \text{ GeV}`$. The same particle was discovered at the same time at Brookhaven by Samuel Ting, by colliding protons on a fixed target. That is a much messier machine: protons contain many quarks and gluons, the strong interactions create many particles, and a new particle is very hard to pick out. An electron-positron collider is very clean, since only energy is created when the two collide; once the energy scale of the new particle was known, the SLAC machine was set to that energy and the particle was seen immediately. The two groups shared the Nobel Prize. The discovery, in October 1974, was called the "October Revolution": before it, people did not quite believe that quarks exist, despite many models and other evidence. The charm quark is heavy, so $`c`$ and $`\bar{c}`$ are bound not very strongly, and this was the first direct evidence of quarks.

More generally, by looking at $`e^{+} e^{-} \to \text{hadrons}`$ one can show that **quarks have three colors**. Once we have calculated the process [(24.1)](#eq-24.1), it will be clear why.

From the questions:

- For the proton, the neutron and the pion the quarks are bound very tightly, which is why their existence was doubted for many years. The charm quark is very heavy, and $`c \bar{c}`$ forms a weakly bound state, in which the internal structure can be probed much more easily.
- Why is the most important machine today a hadron collider, if electron colliders are so much cleaner? Electrons moving in a circle lose a lot of energy to synchrotron radiation, much more than protons, so an electron collider has to be built along a straight line, and a straight line needs a very long distance for a high energy. Proton colliders reach higher energies more easily. For the next generation after the LHC, people are talking about building an electron collider again.

<a id="s-24-2"></a>

## 24.2 The Amplitude

<sup>[▶ 10:53](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=653s)</sup>

We now calculate the cross section of this diagram. We label the electron by its momentum and spin $`( p_{1} , r_{1} )`$, the positron by $`( p_{2} , \bar{r}_{2} )`$ (the bar says that it is an antiparticle), $`b`$ by $`( k_{1} , s_{1} )`$, and $`\bar{b}`$ by $`( k_{2} , \bar{s}_{2} )`$:

![Figure 24.1](images/notes-lec24-fig1.svg)

_Figure 24.1: The diagram of $`e^{+} e^{-} \to b \bar{b}`$, time going up, with the momenta and spins of the four particles and the two vertices $`- i e \gamma^{\mu}`$ and $`- i e \gamma^{\nu}`$ (board at ▶ 15:30)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 15:30](images/notes-lec24-fig1.png)

</details>

We consider the **unpolarized** process. Since we do not measure individual polarizations, we sum over the polarizations of the final states; and we average over the polarizations of the initial states. As discussed at the end of [last lecture](26-lecture-23-cross-section-and-decay-rate.md), this gives a factor $`\tfrac{1}{4}`$ from the average over the spins of the two initial particles, and then the sum over the spins of all the particles:

<a id="eq-24.2"></a>

```math
\frac{d \sigma}{d \Omega} \propto \frac{1}{4} \sum_{\text{spin}} | \mathcal{M} |^{2} . \qquad \text{(24.2)}
```

To find $`\mathcal{M}`$ we follow the rules, along each fermion line. Each vertex gives $`- i e \gamma^{\mu}`$. For the photon propagator we take the Lorentz gauge with $`\xi = 1`$. Following the electron line and then the line of $`b`$,

<a id="eq-24.3"></a>

```math
i \mathcal{M} = \bar{v}_{r_{2}} ( p_{2} ) ( - i e \gamma^{\mu} ) u_{r_{1}} ( p_{1} ) \, \frac{- i \eta_{\mu \nu}}{q^{2} - i \epsilon} \, \bar{u}_{s_{1}} ( k_{1} ) ( - i e \gamma^{\nu} ) v_{s_{2}} ( k_{2} ) . \qquad \text{(24.3)}
```

Each factor $`\bar{v} \gamma^{\mu} u`$ is a number: a row vector times a matrix times a column vector. The indices $`\mu`$, $`\nu`$ are contracted with the photon propagator. The momentum of the photon is the sum of the initial momenta,

<a id="eq-24.4"></a>

```math
q = p_{1} + p_{2} \quad \Rightarrow \quad q^{2} = - s , \qquad \text{(24.4)}
```

since $`s = - ( p_{1} + p_{2} )^{2}`$. As $`q^{2}`$ is never zero here, the $`i \epsilon`$ plays no role. Suppressing the momenta and cancelling the factors of $`i`$, we have the shorthand

<a id="eq-24.5"></a>

```math
i \mathcal{M} = \frac{- i e^{2}}{s} \left( \bar{v}_{r_{2}} \gamma^{\mu} u_{r_{1}} \right) \left( \bar{u}_{s_{1}} \gamma_{\mu} v_{s_{2}} \right) . \qquad \text{(24.5)}
```

What remains is to square this, sum over all the spins, and insert the result into the formula for the cross section derived last time. The calculation is a little tedious, but it is the prime example of a QED calculation, and everyone should see one such calculation once in their life, so we do it explicitly.

From the questions: the contraction with $`\eta_{\mu \nu}`$ lowers the index of the second $`\gamma`$, which is why [(24.5)](#eq-24.5) has $`\gamma_{\mu}`$.

<a id="s-24-3"></a>

## 24.3 Squaring and Summing over Spins

<sup>[▶ 17:45](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=1065s)</sup>

Squaring the prefactor gives $`e^{4} / s^{2}`$. To take the modulus squared of each of the two numbers, we multiply it by its complex conjugate; the complex conjugate of $`\bar{v}_{r_{2}} \gamma^{\nu} u_{r_{1}}`$ is $`\bar{u}_{r_{1}} \gamma^{\nu} v_{r_{2}}`$. The original copy carries the index $`\mu`$, the conjugate copy the index $`\nu`$:

<a id="eq-24.6"></a>

```math
| \mathcal{M} |^{2} = \frac{e^{4}}{s^{2}} \operatorname{Tr} \left( \bar{v}_{r_{2}} \gamma^{\mu} u_{r_{1}} \, \bar{u}_{r_{1}} \gamma^{\nu} v_{r_{2}} \right) \operatorname{Tr} \left( \bar{u}_{s_{1}} \gamma_{\mu} v_{s_{2}} \, \bar{v}_{s_{2}} \gamma_{\nu} u_{s_{1}} \right) . \qquad \text{(24.6)}
```

This looks like a big mess. Naively, one would have to insert the explicit spinors $`u`$ and $`v`$ worked out before. Fortunately a series of beautiful tricks makes this unnecessary.

The first trick: each bracket is a number, and the trace of a number is the number itself, so we may put a trace around it, as in [(24.6)](#eq-24.6). The trace is cyclic, so the spinor at the end can be moved to the front, which brings each $`u`$ next to its $`\bar{u}`$ and each $`v`$ next to its $`\bar{v}`$:

<a id="eq-24.7"></a>

```math
| \mathcal{M} |^{2} = \frac{e^{4}}{s^{2}} \operatorname{Tr} \left( v_{r_{2}} \bar{v}_{r_{2}} \gamma^{\mu} u_{r_{1}} \bar{u}_{r_{1}} \gamma^{\nu} \right) \operatorname{Tr} \left( u_{s_{1}} \bar{u}_{s_{1}} \gamma_{\mu} v_{s_{2}} \bar{v}_{s_{2}} \gamma_{\nu} \right) . \qquad \text{(24.7)}
```

Now a column times a row is a matrix, so inside each trace we have a product of four matrices, and the trace gives a number.

Next we sum over all the spins $`r_{1}`$, $`r_{2}`$, $`s_{1}`$, $`s_{2}`$, and use a result from our discussion of Dirac spinors ([Lecture 15](18a-lecture-15-notes.md#eq-15.31)). For on-shell spinors, that is, spinors that satisfy the equation of motion,

<a id="eq-24.8"></a>

```math
\sum_{r} u_{r} ( p ) \, \bar{u}_{r} ( p ) = i ( i {p\!\!\!/} + m ) , \qquad \sum_{s} v_{s} ( k ) \, \bar{v}_{s} ( k ) = - i ( - i {k\!\!\!/} + m ) . \qquad \text{(24.8)}
```

The spin sum produces exactly these combinations. Let $`m`$ be the mass of $`e^{\pm}`$ and $`m'`$ the mass of $`b`$, $`\bar{b}`$. Then

<a id="eq-24.9"></a>

```math
\frac{1}{4} \sum_{r_{1} , r_{2} , s_{1} , s_{2}} | \mathcal{M} |^{2} = \frac{e^{4}}{4 s^{2}} \operatorname{Tr} \left( ( - i {p\!\!\!/}_{2} + m ) \gamma^{\mu} ( i {p\!\!\!/}_{1} + m ) \gamma^{\nu} \right) \operatorname{Tr} \left( ( i {k\!\!\!/}_{1} + m' ) \gamma_{\mu} ( - i {k\!\!\!/}_{2} + m' ) \gamma_{\nu} \right) . \qquad \text{(24.9)}
```

The spin sum is crucial for this simplification: without using the explicit expressions of $`u`$ and $`v`$, everything is written in terms of $`{p\!\!\!/}`$ and $`{k\!\!\!/}`$.

<a id="s-24-4"></a>

## 24.4 Evaluating the Traces

<sup>[▶ 27:13](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=1633s)</sup>

Now we evaluate the traces. This is where the exercises of [problem set 7](51-problem-set-7.md) become useful. Each $`{p\!\!\!/}`$ is one gamma matrix, so inside each trace there are at most four gamma matrices, and, depending on the term, also three or two. We need

<a id="eq-24.10"></a>

```math
\begin{aligned} \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} \gamma^{\rho} ) &= 4 ( \eta^{\mu \nu} \eta^{\lambda \rho} + \eta^{\mu \rho} \eta^{\nu \lambda} - \eta^{\mu \lambda} \eta^{\nu \rho} ) , \\ \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} \gamma^{\lambda} ) &= 0 , \qquad \operatorname{Tr} ( \gamma^{\mu} \gamma^{\nu} ) = 4 \eta^{\mu \nu} . \end{aligned} \qquad \text{(24.10)}
```

Inserting these is mechanical, and we do not do it explicitly. The answer is slightly long, but it is instructive to see it:

<a id="eq-24.11"></a>

```math
\frac{1}{4} \sum_{\text{spin}} | \mathcal{M} |^{2} = \frac{8 e^{4}}{s^{2}} \Big[ ( k_{1} \cdot p_{1} ) ( k_{2} \cdot p_{2} ) + ( p_{1} \cdot k_{2} ) ( p_{2} \cdot k_{1} ) - m^{2} ( k_{1} \cdot k_{2} ) - m'^{2} ( p_{1} \cdot p_{2} ) + 2 m^{2} m'^{2} \Big] . \qquad \text{(24.11)}
```

We discussed before that the amplitude squared must be a Lorentz scalar, and here we see it explicitly: it involves only $`m^{2}`$, $`m'^{2}`$, and dot products of the initial and final momenta. Because of momentum conservation, only two of these dot products are independent Lorentz invariants, and it is convenient to write everything in terms of the Mandelstam variables $`s`$, $`t`$, $`u`$ defined previously:

<a id="eq-24.12"></a>

```math
\begin{aligned} 2 k_{1} \cdot p_{1} &= t - m^{2} - m'^{2} = 2 k_{2} \cdot p_{2} , \\ 2 k_{1} \cdot p_{2} &= 2 k_{2} \cdot p_{1} = u - m^{2} - m'^{2} , \\ - 2 p_{1} \cdot p_{2} &= s - 2 m^{2} , \\ - 2 k_{1} \cdot k_{2} &= s - 2 m'^{2} . \end{aligned} \qquad \text{(24.12)}
```

Applying these to [(24.11)](#eq-24.11),

<a id="eq-24.13"></a>

```math
\frac{1}{4} \sum_{\text{spin}} | \mathcal{M} |^{2} = \frac{2 e^{4}}{s^{2}} \Big[ ( t - m^{2} - m'^{2} )^{2} + ( u - m^{2} - m'^{2} )^{2} + 2 s ( m^{2} + m'^{2} ) \Big] , \qquad s + t + u = 2 ( m^{2} + m'^{2} ) . \qquad \text{(24.13)}
```

With the last relation one of the three variables can be eliminated. This concludes the calculation of the scattering amplitude; it is expressed nicely in terms of the $`s , t , u`$ variables.

<a id="s-24-5"></a>

## 24.5 The Cross Section in the Center of Mass Frame

<sup>[▶ 34:30](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=2070s)</sup>

Our goal is the total cross section, and the simplest frame is the center of mass frame. There, as found last time,

<a id="eq-24.14"></a>

```math
\frac{d \sigma}{d \Omega_{\text{cm}}} = \frac{| \mathcal{M} |^{2} \, | \vec{p}_{\text{cm}}' |}{64 \pi^{2} s \, | \vec{p}_{\text{cm}} |} , \qquad \text{(24.14)}
```

where $`\vec{p}_{\text{cm}}`$ is the momentum of the initial particles and $`\vec{p}_{\text{cm}}'`$ that of the final particles in the center of mass frame, and $`| \mathcal{M} |^{2}`$ stands for the spin average [(24.13)](#eq-24.13). The momenta are

<a id="eq-24.15"></a>

```math
p_{1} = ( E , \vec{p}_{\text{cm}} ) , \quad p_{2} = ( E , - \vec{p}_{\text{cm}} ) , \quad k_{1} = ( E' , \vec{p}_{\text{cm}}' ) , \quad k_{2} = ( E' , - \vec{p}_{\text{cm}}' ) . \qquad \text{(24.15)}
```

The two initial particles have the same energy $`E`$ because they have the same mass, and likewise for the final particles. Energy conservation, $`2 E = 2 E'`$, gives $`E' = E`$, so we can forget about $`E'`$. Since $`p_{1} + p_{2} = ( 2 E , 0 )`$,

<a id="eq-24.16"></a>

```math
E = \frac{1}{2} \sqrt{s} \quad ( s = 4 E^{2} ) , \qquad | \vec{p}_{\text{cm}} |^{2} = \frac{s}{4} - m^{2} , \qquad | \vec{p}_{\text{cm}}' |^{2} = \frac{s}{4} - m'^{2} . \qquad \text{(24.16)}
```

Similarly one can express $`t`$ and $`u`$ in terms of the center of mass quantities. The result is

<a id="eq-24.17"></a>

```math
\frac{1}{4} \sum_{\text{spin}} | \mathcal{M} |^{2} = e^{4} \left[ 1 + \frac{m^{2} + m'^{2}}{E^{2}} + \frac{| \vec{p}_{\text{cm}} |^{2} | \vec{p}_{\text{cm}}' |^{2} \cos^{2} \theta}{E^{4}} \right] , \qquad \text{(24.17)}
```

where $`\theta`$ is the scattering angle, the angle between $`\vec{p}_{\text{cm}}`$ of the incoming electron and $`\vec{p}_{\text{cm}}'`$ of the outgoing particle (drawn on the board as a line coming in from the left and a line going out at the angle $`\theta`$). The dependence on $`\theta`$ comes from $`t`$ and $`u`$.

Now everything is known: $`| \vec{p}_{\text{cm}} |`$, $`| \vec{p}_{\text{cm}}' |`$ and the amplitude are expressed in terms of $`s`$ (or $`E`$) and $`\theta`$, and we insert them into [(24.14)](#eq-24.14). Nothing depends on the azimuthal angle $`\phi`$, so that integral is trivial, and only the $`\theta`$ integral remains. The final answer is

<a id="eq-24.18"></a>

```math
\sigma_{\text{tot}} = \int \frac{d \sigma}{d \Omega_{\text{cm}}} \sin \theta \, d \theta \, d \phi = \frac{4 \pi \alpha^{2}}{3 s} \, \frac{\sqrt{1 - \frac{m'^{2}}{E^{2}}}}{\sqrt{1 - \frac{m^{2}}{E^{2}}}} \left( 1 + \frac{m^{2}}{2 E^{2}} \right) \left( 1 + \frac{m'^{2}}{2 E^{2}} \right) , \qquad \alpha = \frac{e^{2}}{4 \pi} , \qquad \text{(24.18)}
```

where $`\alpha`$ is the fine-structure constant. This is the answer to compare with experiments.

The answer is almost completely symmetric in $`m`$ and $`m'`$, except for the ratio of square roots: there $`m`$ is downstairs and $`m'`$ upstairs. The factor upstairs is key. To produce $`b`$ and $`\bar{b}`$, the total energy must be large enough,

<a id="eq-24.19"></a>

```math
2 E \geq 2 m' , \qquad \text{(24.19)}
```

and as $`E`$ decreases to $`m'`$ the factor $`\sqrt{1 - m'^{2} / E^{2}}`$ goes to zero, and with it the cross section.

From the questions:

- The two final particles have the same energy because they have the same mass and, in the center of mass frame, opposite momenta. In this annihilation process the particle and the antiparticle are always created together.
- What happens when the square root downstairs vanishes, as $`E \to m`$? The lecturer did not remember the answer and promised to look it up (see the note below).

> [!NOTE]
> **Note by Claude.** On the last question: $`1 / \sqrt{1 - m^{2} / E^{2}} = E / | \vec{p}_{\text{cm}} |`$ comes from the flux factor $`1 / | \vec{p}_{\text{cm}} |`$ in [(24.14)](#eq-24.14). In $`e^{+} e^{-} \to \mu^{+} \mu^{-}`$ it plays no role, since $`E \geq m_{\mu} \gg m_{e}`$. It matters when heavy particles annihilate into lighter ones ($`m > m'`$): as $`E \to m`$ the initial particles come to rest in the center of mass frame, their relative velocity $`v`$ goes to zero, and $`\sigma`$ grows like $`1 / v`$. The quantity that is measured, the rate of reactions, is proportional to $`\sigma v`$, and that stays finite.

<a id="s-24-6"></a>

## 24.6 Muon Pair Production

<sup>[▶ 45:40](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=2740s)</sup>

Now consider specific cases, first $`e^{+} + e^{-} \to \mu^{+} + \mu^{-}`$. The muon is the next massive lepton after the electron. Here

<a id="eq-24.20"></a>

```math
m^{2} = m_{e}^{2} , \qquad m'^{2} = m_{\mu}^{2} , \qquad m_{\mu} = 207 \, m_{e} , \qquad \text{(24.20)}
```

with $`m_{e} = 0.511 \text{ MeV}`$. To create the muons, the initial total energy must satisfy

<a id="eq-24.21"></a>

```math
\sqrt{s} = 2 E \geq 2 m_{\mu} , \qquad E \geq m_{\mu} \gg m_{e} . \qquad \text{(24.21)}
```

$`E`$ is about 200 times larger than $`m_{e}`$, so for all purposes we can neglect the electron mass, the ratio $`m_{e}^{2} / E^{2}`$ is tiny, and we **can set $`m_{e} = 0`$**: the square root downstairs in [(24.18)](#eq-24.18) and the factor $`1 + m^{2} / 2 E^{2}`$ both become $`1`$. There are two interesting regimes.

**(1) Production near the threshold**, $`| \vec{p}_{\text{cm}}' | \ll m_{\mu}`$. Then $`E \approx m_{\mu}`$, $`s \approx 4 m_{\mu}^{2}`$, and expanding in $`| \vec{p}_{\text{cm}}' | / m_{\mu}`$,

<a id="eq-24.22"></a>

```math
\frac{d \sigma}{d \Omega_{\text{cm}}} = \frac{\alpha^{2}}{8 m_{\mu}^{2}} \frac{| \vec{p}_{\text{cm}}' |}{m_{\mu}} + \cdots , \qquad \sigma_{\text{tot}} = \frac{\pi \alpha^{2}}{2 m_{\mu}^{2}} \frac{| \vec{p}_{\text{cm}}' |}{m_{\mu}} + \cdots . \qquad \text{(24.22)}
```

Here we see explicitly that at the threshold, where $`| \vec{p}_{\text{cm}}' | \to 0`$, the cross section goes to zero.

**(2) The ultra-relativistic regime**, $`E \gg m_{\mu}`$ (and so also $`E \gg m_{e}`$). Now we can take both masses to be zero, and find

<a id="eq-24.23"></a>

```math
\frac{d \sigma}{d \Omega_{\text{cm}}} = \frac{\alpha^{2}}{4 s} ( 1 + \cos^{2} \theta ) , \qquad \sigma_{\text{tot}} = \frac{4 \pi \alpha^{2}}{3 s} . \qquad \text{(24.23)}
```

This final formula is very simple, and it could have been written down without any calculation, up to the prefactor, on dimensional grounds. If the initial and the final particles are massless, the only scale in the process is $`s`$. A cross section has the dimension of an area, so it must go as $`1 / s`$. The factor $`\alpha^{2}`$ comes from the two vertices of the tree-level process.

One often plots $`s \, \sigma_{\text{tot}}`$ as a function of $`\sqrt{s}`$. It starts at the threshold $`\sqrt{s} = 2 m_{\mu}`$, rises from zero like a square root, and approaches the constant $`4 \pi \alpha^{2} / 3`$:

![Figure 24.2](images/notes-lec24-fig2.svg)

_Figure 24.2: $`s \, \sigma_{\text{tot}}`$ of $`e^{+} e^{-} \to \mu^{+} \mu^{-}`$ against $`\sqrt{s}`$: zero below $`2 m_{\mu}`$, approaching $`4 \pi \alpha^{2} / 3`$ (dashed) at high energy (board at ▶ 56:20)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 56:20](images/notes-lec24-fig2.png)

</details>

<a id="s-24-7"></a>

## 24.7 Hadron Production and the Number of Colors

<sup>[▶ 56:20](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=3380s)</sup>

Now we use this process to show that quarks have three colors. Consider $`e^{+} + e^{-} \to \text{hadrons}`$. This seems a very complicated process. The electron and the positron create a quark and an antiquark,

<a id="eq-24.24"></a>

```math
e^{+} + e^{-} \to q + \bar{q} \longrightarrow \text{hadrons} . \qquad \text{(24.24)}
```

But quarks are confined: QCD is strongly interacting, and we do not observe individual quarks; they are confined inside protons, pions, and so on. The quark and the antiquark created cannot survive on their own. Their presence polarizes the vacuum and creates many other particles along with them, and in the end the detector sees a complicated product of many hadrons (protons, neutrons, pions and other things), never the quarks themselves.

How can we hope to understand the process by measuring such a complicated product? The key is the following. The probability of going to any individual set of hadrons is complicated. But consider the so-called **inclusive** process, which goes to all possible hadrons. The total cross section is the total probability to create $`q \bar{q}`$. What happens to them afterwards is complicated, but it is unitary: with probability $`1`$ they go to some final products. So

<a id="eq-24.25"></a>

```math
\sigma_{\text{tot}} ( e^{+} e^{-} \to q \bar{q} ) = \text{inclusive cross section for all hadron products} , \qquad \text{(24.25)}
```

and in this way we can measure the process indirectly, without measuring the quarks.

We do not choose which quark is produced, so we sum over the types of quarks $`i`$. Each process has the same diagram; the only difference is that the quark has a different charge from the electron. At the quark vertex the electron's $`e`$ is replaced by $`Q_{i} e`$ (the board has $`i Q_{i} e \gamma^{\nu}`$ there and $`- i e \gamma^{\mu}`$ at the electron vertex), where $`Q_{i}`$ is the charge of the quark $`q_{i}`$ in units of $`e`$. The amplitude is multiplied by $`Q_{i}`$, the cross section by $`Q_{i}^{2}`$, and everything else is exactly as for the muon:

<a id="eq-24.26"></a>

```math
\sigma_{\text{tot}} ( \text{to all hadrons} ) = \sum_{i} \sigma ( e^{+} e^{-} \to q_{i} + \bar{q}_{i} ) = N_{c} \sum_{i} Q_{i}^{2} \, \sigma_{e^{+} e^{-} \to \mu^{+} \mu^{-}} . \qquad \text{(24.26)}
```

Here $`i`$ runs over the flavors of quarks (up, down, charm, …) that are allowed by the initial energy: quarks too heavy to be created are not included. $`N_{c}`$ is the number of colors of each quark; it multiplies the sum because all the colors have the same charge.

From the questions:

- The hadronization of the quarks is a very complicated process, which we cannot calculate; it is a huge field of study. We do not need it: it happens with probability $`1`$, so the probability of $`e^{+} e^{-} \to q \bar{q}`$ is the total probability to go to hadrons. Experimentally one simply measures all possible products.
- Other processes can also happen, but the diagram computed here is the leading process, and [(24.26)](#eq-24.26) is the leading approximation.

**The ratio R**

<sup>[▶ 1:05:57](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=3957s)</sup>

The muon cross section factorizes, so we define

<a id="eq-24.27"></a>

```math
R \equiv \frac{\sigma_{e e \to \text{hadrons}}}{\sigma_{e e \to \mu^{+} \mu^{-}}} = N_{c} \sum_{i} Q_{i}^{2} . \qquad \text{(24.27)}
```

The quarks we know, with their charges and twice their masses (rough numbers; for the charm and the bottom quark, the threshold of the pair):

| | $`u`$ | $`d`$ | $`s`$ | $`c`$ | $`b`$ |
|---|---|---|---|---|---|
| $`Q`$ | $`\tfrac{2}{3}`$ | $`- \tfrac{1}{3}`$ | $`- \tfrac{1}{3}`$ | $`\tfrac{2}{3}`$ | $`- \tfrac{1}{3}`$ |
| $`2 m`$ | a few MeV | a few MeV | 190 MeV | 3.1 GeV | 9.5 GeV |

There is also the top quark, which is very heavy; its production is complicated, and we leave it out. Then, as a function of the energy,

<a id="eq-24.28"></a>

```math
R = \begin{cases} N_{c} \left( \left( \frac{2}{3} \right)^{2} + 2 \left( - \frac{1}{3} \right)^{2} \right) = N_{c} \cdot \frac{2}{3} , & \sqrt{s} < 3 \text{ GeV} , \\ N_{c} \cdot \frac{10}{9} , & \sqrt{s} \in ( 3 \text{ GeV} , 9.5 \text{ GeV} ) , \\ N_{c} \left( \frac{10}{9} + \left( - \frac{1}{3} \right)^{2} \right) = N_{c} \cdot \frac{11}{9} , & \sqrt{s} > 9.5 \text{ GeV} . \end{cases} \qquad \text{(24.28)}
```

Below 3 GeV only $`u`$, $`d`$, $`s`$ can be produced. Above the charm threshold we add $`( \tfrac{2}{3} )^{2}`$, and above the bottom threshold another $`( \tfrac{1}{3} )^{2}`$.

Plotting $`R`$ as measured against $`\sqrt{s}`$, one sees a step at about 3 GeV and another at about 10 GeV. The first plateau is at 2 (within the error bars), the second a little more than 3, the third around 4. Comparing with [(24.28)](#eq-24.28), one concludes that

<a id="eq-24.29"></a>

```math
N_{c} = 3 . \qquad \text{(24.29)}
```

![Figure 24.3](images/notes-lec24-fig3.svg)

_Figure 24.3: Sketch of $`R`$ against $`\sqrt{s}`$ (in GeV): steps at about 3 and 10, plateaus at 2, a little above 3, and near 4, which gives $`N_{c} = 3`$ (board at ▶ 1:12:40)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:12:40](images/notes-lec24-fig3.png)

</details>

So this very simple process has important, in fact quite profound, physical implications.

From the questions: yes, going to hadrons is the dominant outcome of electron-positron annihilation ($`R`$ is larger than $`1`$).

<a id="s-24-8"></a>

## 24.8 Crossing Symmetry

<sup>[▶ 1:13:40](https://www.youtube.com/watch?v=tkglOK3ZEsI&t=4420s)</sup>

With the few minutes left, a word on the next topic. Consider again

<a id="eq-24.30"></a>

```math
\text{(a)} \quad e^{+} + e^{-} \to \mu^{+} + \mu^{-} , \qquad \text{(24.30)}
```

with momenta $`p_{1}`$, $`p_{2}`$ in and $`k_{1}`$, $`k_{2}`$ out. We drew the diagram with time going up, so $`p_{1}`$, $`p_{2}`$ are the initial state and $`k_{1}`$, $`k_{2}`$ the final state. Now view the same diagram **sideways**, with time going to the right. The left two lines are then the initial state: an electron and a muon (we draw the arrows so that the line coming in is the $`\mu^{-}`$). The lines going out are again particles, an electron and a muon. Viewed sideways, the diagram describes

<a id="eq-24.31"></a>

```math
\text{(b)} \quad e^{-} + \mu^{-} \to e^{-} + \mu^{-} . \qquad \text{(24.31)}
```

Redrawn with time going up, it is the diagram of electron-muon scattering:

![Figure 24.4](images/notes-lec24-fig4.svg)

_Figure 24.4: Left, the diagram of (a) $`e^{+} e^{-} \to \mu^{+} \mu^{-}`$ with momenta $`p_{1}`$, $`p_{2}`$, $`k_{1}`$, $`k_{2}`$, time going up; right, the same diagram viewed sideways and redrawn: (b) $`e^{-} \mu^{-} \to e^{-} \mu^{-}`$ (board at ▶ 1:17:40)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:17:40](images/notes-lec24-fig4.png)

</details>

Is there a relation between the two processes, obtained by exchanging part of the initial state with part of the final state? It turns out that there is a very nice relation between them: if you know one of them, it helps you deduce the other. We will do this next time.

---

[← Lecture 23 Notes](26a-lecture-23-notes.md) · [Contents](00-contents.md) · [Lecture 24: transcript](27-lecture-24-elementary-processes-in-qed-i.md) · [Lecture 25 Notes →](28a-lecture-25-notes.md)
