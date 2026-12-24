<!-- pdf2md:added -->
[← Lecture 25 Notes](28a-lecture-25-notes.md) · [Contents](00-contents.md) · [Lecture 26: transcript](29-lecture-26-quantum-fluctuations-and-renormalization.md)

---

# Lecture 26 Notes

<sup>Lecture 26 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=5sQRaJTogZw), the text between them is rewritten from the [transcript](29-lecture-26-quantum-fluctuations-and-renormalization.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-26-may-12-2023"></a>Lecture 26 (May 12, 2023)

_Quantum fluctuations and renormalization: loop diagrams and their divergences, the program of renormalization, bare and physical mass, charge and fields, the three simplest one-loop diagrams of QED, the magnetic moment of the electron: g = 2 from the nonrelativistic limit of the Dirac equation (the Pauli equation) and the anomalous magnetic moment._

<a id="s-26-1"></a>

## 26.1 Tree-Level Diagrams

<sup>[▶ 0:10](https://www.youtube.com/watch?v=5sQRaJTogZw&t=10s)</sup>

Last lecture we discussed Compton scattering. With that example we have essentially covered all the tree-level diagrams of QED. The diagrams we have encountered so far are without loops; they are called **tree-level diagrams**. You now have all the tools to treat any tree-level diagram. But many important things are missing from tree-level diagrams alone, and today we talk about how to go beyond them: about **quantum fluctuations and renormalization** (on the board, section 6.4 of the course). This is a very big subject, which makes up a big chunk of Quantum Field Theory II; here we only give a preview of the basic ideas.

What is the key feature of tree-level diagrams, other than that they look like trees? In tree-level diagrams, **all intermediate momenta are determined from the external ones**: the momentum in every propagator is fixed by the external momenta, and there is no momentum integration. This looks like a simple mathematical feature, but there is a profound difference, both mathematical and physical, when loops are included.

<a id="s-26-2"></a>

## 26.2 Loop Diagrams

<sup>[▶ 4:53](https://www.youtube.com/watch?v=5sQRaJTogZw&t=293s)</sup>

Here are the simplest examples with loops.

1. **The electron propagator.** To the line of the electron we add a photon line, which leaves the electron line and comes back to it. Now there is a loop, made of the photon line and a piece of the electron line. The electron propagates, emits a photon, and then absorbs it again. The photon is purely virtual, but such a process affects the propagation of the electron. One can think of the photon as something that fluctuates out of the vacuum.

2. **The photon propagator.** The photon breaks up into an electron and a positron, and the pair then annihilates to form a photon again. The initial state is still one photon and the final state is still one photon, but something happens in between, which again can be interpreted as a vacuum fluctuation. The electron and positron are completely virtual: there are no real electrons one could detect.

3. **The vertex.** The electron–photon vertex is $`- i e \gamma^{\mu}`$. It too can be corrected: the electron, before it meets the photon, emits a photon, which is absorbed by the outgoing electron. This is called the **vertex correction**.

The first two correct the propagators, the third corrects the vertex.

![Figure 26.1](images/notes-lec26-fig1.svg)

_Figure 26.1: The simplest loop diagrams: the correction to the electron propagator (with the loop momentum $`k`$ marked), the correction to the photon propagator, and the vertex correction (top right) (board at ▶ 9:20)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 9:20](images/notes-lec26-fig1.png)

</details>

> [!NOTE]
> **Note by Claude.** The board labels the vertex $`i e \gamma^{\mu}`$ (and $`i e_{B} \gamma^{\mu}`$ in [Section 26.5](#s-26-5)). The text writes $`- i e \gamma^{\mu}`$, the Feynman rule of the course, [(22.17)](25a-lecture-22-notes.md#eq-22.17), which follows from the term $`- e \bar{\psi} \gamma^{\mu} \psi A_{\mu}`$ of the Lagrangian; the amplitudes in the [problem set 12 solutions](62-problem-set-12-solutions.md) carry the same $`- i e \bar{u} \gamma^{\mu} u`$. Nothing in this lecture depends on the sign.

**Mathematical new features.** <sup>[▶ 7:41](https://www.youtube.com/watch?v=5sQRaJTogZw&t=461s)</sup> In each of these diagrams there is a single loop, and the momentum in the loop, call it $`k`$, is free: it is no longer determined by the external momenta, so we have to integrate over it,

<a id="eq-26.1"></a>

```math
\int \frac{d^{4} k}{( 2 \pi )^{4}} \cdots , \qquad \text{which includes the region } | k^{0} | , \, | \vec{k} | \to \infty . \qquad \text{(26.1)}
```

This may not look like a big deal, but it is. By definition the integration runs over all momenta: each component of $`k`$ goes from $`- \infty`$ to $`+ \infty`$, and so the region in which $`k^{0}`$ and the magnitude of $`\vec{k}`$ go to infinity is included. With such an infinite range of integration it is possible to get divergences.

<a id="s-26-3"></a>

## 26.3 Divergences and the Program of Renormalization

<sup>[▶ 9:54](https://www.youtube.com/watch?v=5sQRaJTogZw&t=594s)</sup>

In fact divergences do happen, and almost everywhere: whenever one looks at loop diagrams one essentially always finds them. And these divergences are more complicated than the ones we have seen so far. Those could be treated in a simple way: we added or subtracted an infinite constant (redefining the energy or the charge), or we multiplied by an infinite constant, which goes away when one takes ratios. The divergences of loop diagrams come from integrating complicated expressions, and **they cannot be removed by simple subtractions or divisions**. So the **results from these diagrams are not well defined**: the expressions one gets do not make sense.

When one encounters a divergence, one obvious reason is that one made a mistake. But if everything was done right, a divergence is an opportunity: it is mathematics telling us that there is some important physics we do not understand. If one understood everything, there would by definition be no divergences.

What physics is missing here is simple. The divergent region is where the momenta go to infinity: very high energy, very large momentum, in other words very short distances. **The divergences come from the naive extrapolation of QED to arbitrarily high energy scales.** We use the framework of QED, yet the integration includes arbitrarily large momenta. Nobody tells us that QED is valid at very high energies: experiments cannot probe arbitrarily high energies or short distances, because of the limits of our energy resolution. So there is no reason to trust QED for $`k^{0}`$ and $`\vec{k}`$ going to infinity.

What should one do? The simplest thing, as people did in the 1930s when they first met this problem, is to put in a cut-off and include only the energies we can access. But which cut-off? Ideally it should be at the boundary of the validity of QED, and before one can probe the scale at which QED breaks down, one does not know where that is. So for many years people thought that such diagrams make no physical sense, because we do not know the short-distance physics, and they gave up on them.

Then, after the Second World War, in the **late 1940s**, a few young physicists, **Feynman** and **Schwinger** in the United States and **Tomonaga** in Japan, said: even though there are these divergences, and even though we do not understand the short-distance physics, let us see whether by brute force we can design some mathematical way to get rid of the divergences and get sensible results. It was a crazy starting point, since the physical reason for the divergences is very clear. But they **managed to find a way to remove the divergences and get physically sensible answers from such diagrams**. At the beginning their work was very complicated and very few people understood it. Schwinger and Tomonaga used the complicated perturbation theory one uses in nonrelativistic physics; Feynman invented Feynman diagrams to do these calculations. Soon afterwards **Dyson** understood all their work and greatly simplified it; the current understanding essentially comes from his simplification. Dyson ran a kind of training camp in Feynman diagrams at the Institute for Advanced Study when he was a member there; people who went through it learned the technique from him and spread it to all other places.

The well-defined mathematical procedure for getting rid of the divergences and obtaining physically sensible answers is called the **program of renormalization**.

It is a funny story. We do know where the divergences come from: our lack of understanding of short-distance physics. Normally one believes that a divergence can only be cured by understanding that physics. That is what most people thought at the time, including the giants of quantum mechanics, such as Dirac and Pauli: they believed that something radical had to be done to QED, some completely new formalism invented, to make sense of it. Dyson later commented that the young people were conservative: they did not think about grand new physics, they just wanted to make sense of the calculations, one calculation at a time. The young people turned out to be right.

Their result was radical in its own way: they realized that the divergences, even though they are there, do not affect the observable physics one can measure, so there is a mathematical trick to remove them. The first quantity calculated this way, at the end of the 1940s, was the anomalous magnetic moment of the electron, which requires the vertex correction (the third diagram above; see [Sections 26.6](#s-26-6) and [26.8](#s-26-8)). Schwinger did the calculation, and it agreed very well with experiment: a triumph. Still, for many years many people doubted the program of renormalization and thought it was just a mathematical trick to get an answer. Only much later, in the late 1960s and 1970s, when **Ken Wilson** came up with the **renormalization group**, did people finally understand the physical basis of the program of renormalization. That was revolutionary progress. All of this is covered in detail in Quantum Field Theory II.

From the questions:

- The divergence is not a feature of the perturbative expansion; it is a genuine problem, which comes from extrapolating QED to arbitrarily high energy scales.
- Renormalization is not a matter of the loop diagrams being more accurate than tree-level ones; it is a sensible way of hiding the divergences. We do not go into the details today; only the results are told.

<a id="s-26-4"></a>

## 26.4 Physical New Features

<sup>[▶ 26:04](https://www.youtube.com/watch?v=5sQRaJTogZw&t=1564s)</sup>

Mathematically, loops bring divergences, which one has to find a way to remove. Physically, there are also important new conceptual features.

**(a) Loops include the quantum fluctuations of the vacuum.** The electron–positron pair and the photons in the loop diagrams are virtual particles that come from vacuum fluctuations. One can show rigorously that **tree-level diagrams can be obtained by solving the equations of motion perturbatively**: write down the nonlinear equations of motion of QED, with the coupling $`e`$, and solve them order by order in $`e`$. All tree-level diagrams can be understood from that process. The equations of motion capture classical physics, while the genuinely quantum physics comes from the path integral, in which one integrates over all possible configurations; those features of the path integral are not captured by tree-level diagrams. Tree-level diagrams do contain quantum physics (the very notion of particles, the quantization), but not the fluctuations of the vacuum. When we include loops, we finally include the quantum fluctuations.

**(b) The physical mass, the physical charge and the physical fields are not the same as those appearing in the Lagrangian.** <sup>[▶ 30:54](https://www.youtube.com/watch?v=5sQRaJTogZw&t=1854s)</sup> The Lagrangian of QED is

<a id="eq-26.2"></a>

```math
\mathcal{L} = - i \bar{\psi} \left( \gamma^{\mu} ( \partial_{\mu} - i e A_{\mu} ) - m \right) \psi - \frac{1}{4} F^{2} . \qquad \text{(26.2)}
```

We said that $`e`$ is the charge of the electron, $`m`$ its mass, and that $`\psi`$ is the electron field: acting on the vacuum it creates an electron or a positron. Similarly $`A_{\mu}`$ is massless, and acting on the vacuum it creates a photon. When loop effects are included, the mass and the charge we actually measure in the lab are no longer the same as the ones in the Lagrangian. The parameters in the Lagrangian should be viewed just as parameters; the physical mass and charge are functions of them, related to them in a complicated way. Also, the physical field, the one that creates the electron, is no longer given directly by $`\psi`$, but is related to it.

This difference is also called **renormalization**, and it is **due to interactions**. The word is used in two completely different senses: renormalization as the removal of the divergences, and renormalization as the statement that the parameters of the Lagrangian are not the physical mass and charge one measures. The second is in principle not due to the divergences. Heuristically: for a free electron, the mass in the Lagrangian is the mass one measures. With interactions, the electron interacts with the photon in a complicated way, and that interaction can change its mass. So in an interacting theory the quantities in the Lagrangian need not be the quantities one measures: the interactions change how they translate into physical quantities.

To emphasize this, we put a subscript (or superscript) $`B`$ on everything in the Lagrangian:

<a id="eq-26.3"></a>

```math
\mathcal{L} = - i \bar{\psi}_{B} \left( \gamma^{\mu} ( \partial_{\mu} - i e_{B} A_{\mu}^{B} ) - m_{B} \right) \psi_{B} - \frac{1}{4} F_{B}^{2} , \qquad \text{(26.3)}
```

where $`F_{B}`$ is constructed from $`A_{\mu}^{B}`$. These are the **bare** quantities: $`e_{B}`$ is the **bare charge**, $`m_{B}`$ the **bare mass**, and $`\psi_{B}`$, $`A_{\mu}^{B}`$ are the **bare fields**.

From the questions:

- If one ignores the interaction, $`m`$ in [(26.2)](#eq-26.2) is the mass of the particle one measures; including the interaction changes it. This is not related to the Higgs mechanism: the Higgs explains where the parameter $`m`$ comes from, and renormalization comes on top of that.
- The shift of the mass changes the energy one needs to create the particle.

<a id="s-26-5"></a>

## 26.5 The Three Simplest Loop Diagrams

<sup>[▶ 36:52](https://www.youtube.com/watch?v=5sQRaJTogZw&t=2212s)</sup>

We illustrate this with the three diagrams of [Section 26.2](#s-26-2).

**A. The electron propagator.** Calculating the first diagram gives a correction to the propagator of the electron. The tree-level propagator is

<a id="eq-26.4"></a>

```math
\frac{- 1}{i \not{k} - m_{B} + i \epsilon} = \frac{i \not{k} + m_{B}}{k^{2} + m_{B}^{2} - i \epsilon} . \qquad \text{(26.4)}
```

The mass of the electron is the pole of the propagator: inverting it gives $`k^{2} + m_{B}^{2}`$ in the denominator, and the pole is at $`k^{2} = - m_{B}^{2}`$. When the correction is included, the propagator near its pole is modified to

<a id="eq-26.5"></a>

```math
\frac{- Z}{i \not{k} - m + i \epsilon} , \qquad m = m_{B} + \delta m , \qquad \text{(26.5)}
```

where $`m`$ is the **physical mass**. So when this diagram is included, the mass of the electron is shifted from the bare mass. Calculating the diagram one finds that its contribution is infinite; that is why the renormalization (in the first sense) is needed, to obtain the finite quantity $`\delta m`$.

> [!NOTE]
> **Note by Claude.** The board has $`Z`$ in the numerator of [(26.5)](#eq-26.5). Near its pole the corrected propagator is $`Z`$ times the tree-level form [(26.4)](#eq-26.4) with $`m_{B}`$ replaced by $`m`$, so the numerator is $`- Z`$; for $`Z = 1`$, $`\delta m = 0`$ it must reduce to [(26.4)](#eq-26.4). The lecture says the same in words: the residue, which was $`1`$, becomes $`Z`$.

Not only the pole changes, but also the residue: it was $`1`$, and it becomes some other constant $`Z`$. This means that $`\psi_{B}`$ acting on the vacuum no longer creates just the normalized one-particle state $`| k \rangle`$ (written schematically). Before, $`\psi_{B}`$ was given in terms of $`a^{\dagger}`$ and created a particle normalized in a certain way; now there is a prefactor. One normally defines the **physical field** $`\psi`$ as the one that, acting on the vacuum, creates precisely the state:

<a id="eq-26.6"></a>

```math
\psi_{B} | 0 \rangle \to \sqrt{Z} \, | k \rangle , \qquad \psi | 0 \rangle = | k \rangle , \qquad \psi_{B} = \sqrt{Z} \, \psi . \qquad \text{(26.6)}
```

So the magnitude of the field itself is also renormalized.

**B. The photon propagator.** <sup>[▶ 42:59](https://www.youtube.com/watch?v=5sQRaJTogZw&t=2579s)</sup> The second diagram modifies the photon propagator. One finds that the **photon remains massless**: even with such corrections, no mass is generated. Recall why we could not add a mass term to the Maxwell field: gauge invariance. That no mass is generated by the corrections means that the gauge symmetry is maintained. But there is a similar renormalization of the strength of the Maxwell field: the bare field is related to the physical field by a factor, normally called $`Z_{3}`$,

<a id="eq-26.7"></a>

```math
A_{\mu}^{B} = \sqrt{Z_{3}} \, A_{\mu} . \qquad \text{(26.7)}
```

**C. The vertex.** <sup>[▶ 44:42](https://www.youtube.com/watch?v=5sQRaJTogZw&t=2682s)</sup> At tree level the vertex is $`- i e_{B} \gamma^{\mu}`$; at one loop the vertex correction is added to it. This diagram has two effects.

**(i)** It **renormalizes the charge**. Through a complicated calculation one finds that the physical charge, the one we measure, is related to the bare charge by the same factor $`Z_{3}`$ that relates the bare and the physical photon field:

<a id="eq-26.8"></a>

```math
e = \sqrt{Z_{3}} \, e_{B} . \qquad \text{(26.8)}
```

This is important. Because of [(26.7)](#eq-26.7) and [(26.8)](#eq-26.8) the factors $`\sqrt{Z_{3}}`$ cancel in the product,

<a id="eq-26.9"></a>

```math
e_{B} A_{\mu}^{B} = e A_{\mu} , \qquad D_{\mu} = \partial_{\mu} - i e_{B} A_{\mu}^{B} = \partial_{\mu} - i e A_{\mu} , \qquad \text{(26.9)}
```

so the covariant derivative does not change. The structure of the covariant derivative is what gauge invariance needs, so this again is an implication of the gauge symmetry being maintained. Put the other way: if the gauge symmetry is to be maintained, $`e_{B}`$ and $`A_{\mu}^{B}`$ have to renormalize in opposite ways, so that the product stays the same.

**(ii)** It **generates an anomalous magnetic moment**; this is the subject of the rest of the lecture.

From the questions:

- $`Z_{3}`$ is just a constant. It is defined as the residue at the pole of the photon propagator.
- The charge does change: one shifts the value of $`e`$. The change is small, of higher order in $`e`$. But naively all these corrections, $`\delta m`$ and the change from $`e_{B}`$ to $`e`$, are divergent; that is why it is nontrivial to find a scheme that makes sense of these equations.
- $`\sqrt{Z}`$ and $`\sqrt{Z_{3}}`$ are just different numbers: the electron field renormalizes differently from the photon field. That the charge renormalizes with the same $`Z_{3}`$ as the photon field comes out of the requirements of gauge symmetry.

<a id="s-26-6"></a>

## 26.6 The Magnetic Moment of the Electron

<sup>[▶ 49:00](https://www.youtube.com/watch?v=5sQRaJTogZw&t=2940s)</sup>

You may have learned in quantum mechanics that the electron has a magnetic moment, written as

<a id="eq-26.10"></a>

```math
\vec{\mu}_{e} = - \frac{e}{2 m} \, g \, \vec{S} , \qquad \vec{S} = \frac{\vec{\sigma}}{2} . \qquad \text{(26.10)}
```

The electron has a magnetic moment because it has spin $`\tfrac{1}{2}`$; $`\vec{S}`$ is the spin operator, which in the spin-$`\tfrac{1}{2}`$ space is given by the Pauli matrices. $`g`$ is just a number, the **g factor**.

One of the triumphs of the Dirac equation was that it predicts

<a id="eq-26.11"></a>

```math
\text{Dirac equation:} \quad g = 2 . \qquad \text{(26.11)}
```

At the beginning people thought that $`g = 2`$ exactly, and that was considered a triumph of the Dirac equation. But in the 1940s experiments became accurate enough to see that $`g`$ is slightly greater than $`2`$. Today we know

<a id="eq-26.12"></a>

```math
g = 2 \, ( 1 + 0.0011597 ) . \qquad \text{(26.12)}
```

(that accuracy came later). So there was a big question at the time: how does one calculate this small correction? It amounts to calculating the vertex correction. This is what Schwinger did: he calculated the diagram, managed to get rid of the divergence, and reproduced the small correction ([Section 26.8](#s-26-8)).

<a id="s-26-7"></a>

## 26.7 g = 2 from the Dirac Equation

<sup>[▶ 54:45](https://www.youtube.com/watch?v=5sQRaJTogZw&t=3285s)</sup>

Let us see where $`g = 2`$ comes from. (This was at some point meant to be a homework exercise; it never made it into the homework, but it is instructive.) Consider the Dirac equation of the electron coupled to the electromagnetic field,

<a id="eq-26.13"></a>

```math
\left( \gamma^{\mu} ( \partial_{\mu} - i e A_{\mu} ) - m \right) \psi = 0 . \qquad \text{(26.13)}
```

Nothing in this equation shows a magnetic moment. The claim is that in the **nonrelativistic limit** it becomes the Schrödinger equation of a spin-$`\tfrac{1}{2}`$ particle with a magnetic moment, the so-called **Pauli equation**, with precisely $`g = 2`$. (With the vertex correction included, an additional term is generated, which gives the anomalous part.)

**26.7.1 The Dirac Equation in Hamiltonian Form**

<sup>[▶ 56:10](https://www.youtube.com/watch?v=5sQRaJTogZw&t=3370s)</sup>

Recall that the Dirac equation, as originally conceived, was already an equation of the Schrödinger type. Multiplying [(26.13)](#eq-26.13) by $`i \gamma^{0}`$ and moving everything except $`i \partial_{t} \psi`$ to the right gives

<a id="eq-26.14"></a>

```math
i \partial_{t} \psi = H \psi , \qquad H = m \beta + \vec{\alpha} \cdot ( \vec{p} + e \vec{A} ) + e A^{0} , \qquad \text{(26.14)}
```

where $`A^{0}`$ is the time component and $`\vec{A}`$ the vector part of $`A^{\mu}`$, and

<a id="eq-26.15"></a>

```math
\beta = - i \gamma^{0} , \qquad \alpha^{i} = - \gamma^{0} \gamma^{i} , \qquad \vec{p} = - i \nabla . \qquad \text{(26.15)}
```

> [!NOTE]
> **Note by Claude.** The board has $`\alpha^{i} = - i \gamma^{0} \gamma^{i}`$. From $`\gamma^{0} = i \beta`$ and $`\gamma^{i} = i \beta \alpha^{i}`$ of [(13.24)](16a-lecture-13-notes.md#eq-13.24), $`\alpha^{i} = - i \beta \gamma^{i} = - \gamma^{0} \gamma^{i}`$; with the matrices [(26.16)](#eq-26.16) this gives $`\vec{\alpha}`$ as on the board, while $`- i \gamma^{0} \gamma^{i}`$ would give $`i`$ times it.

> [!NOTE]
> **Note by Claude.** [(26.14)](#eq-26.14) is as on the board. Working it out from [(26.13)](#eq-26.13) with [(26.15)](#eq-26.15) and $`A_{0} = - A^{0}`$ gives $`H = m \beta + \vec{\alpha} \cdot ( \vec{p} - e \vec{A} ) + e A^{0}`$. The board's $`\vec{p} + e \vec{A}`$ is the coupling of a particle of the opposite charge, which is the electron of [(26.10)](#eq-26.10) with its charge $`- e`$; the lecture follows it to the end. With $`\vec{p} - e \vec{A}`$ every step below goes through with $`e \to - e`$ in the terms with $`\vec{A}`$ and $`\vec{B}`$, and the moment comes out as $`+ \tfrac{e}{2 m} \, 2 \, \tfrac{\vec{\sigma}}{2}`$: the sign follows the sign of the charge, and $`g = 2`$ either way. The term $`e A^{0}`$ plays no role for $`g`$.

For the nonrelativistic limit it is convenient to use the basis of the gamma matrices that we wrote down at the beginning, when we discussed the Dirac equation (representation I of [(13.19)](16a-lecture-13-notes.md#eq-13.19)); $`1`$ is always the $`2 \times 2`$ identity matrix:

<a id="eq-26.16"></a>

```math
\gamma^{0} = i \begin{pmatrix} 1 & 0 \\ 0 & - 1 \end{pmatrix} , \quad \gamma^{i} = i \begin{pmatrix} 0 & \sigma^{i} \\ - \sigma^{i} & 0 \end{pmatrix} , \qquad \beta = \begin{pmatrix} 1 & 0 \\ 0 & - 1 \end{pmatrix} , \quad \vec{\alpha} = \begin{pmatrix} 0 & \vec{\sigma} \\ \vec{\sigma} & 0 \end{pmatrix} . \qquad \text{(26.16)}
```

We write $`\psi`$ in terms of two upper and two lower components, each of $`\phi`$ and $`\chi`$ having two components:

<a id="eq-26.17"></a>

```math
\psi = \begin{pmatrix} \phi \\ \chi \end{pmatrix} . \qquad \text{(26.17)}
```

Inserting all this into [(26.14)](#eq-26.14) gives

<a id="eq-26.18"></a>

```math
\begin{aligned} i \partial_{t} \phi &= m \phi + \vec{\sigma} \cdot ( \vec{p} + e \vec{A} ) \chi + e A^{0} \phi , \\ i \partial_{t} \chi &= - m \chi + \vec{\sigma} \cdot ( \vec{p} + e \vec{A} ) \phi + e A^{0} \chi . \end{aligned} \qquad \text{(26.18)}
```

So far we have done nothing: this is the same equation written in a different form.

**26.7.2 The Nonrelativistic Limit**

<sup>[▶ 1:00:27](https://www.youtube.com/watch?v=5sQRaJTogZw&t=3627s)</sup>

In the nonrelativistic limit, $`\vec{p}`$ acting on the wave function is essentially the spatial momentum, which we take to be $`m \vec{v}`$ with $`v \ll 1`$. $`e A^{0}`$ has the units of an energy, so it should be of order $`m v^{2}`$, and $`e \vec{A}`$ should be of the same order as $`\vec{p}`$:

<a id="eq-26.19"></a>

```math
| \vec{p} | \sim m v , \quad v \ll 1 , \qquad e A^{0} \sim m v^{2} , \qquad | e \vec{A} | \sim m v . \qquad \text{(26.19)}
```

A typical wave function has the time dependence

<a id="eq-26.20"></a>

```math
\psi \sim e^{- i E t} , \qquad E = m + \frac{1}{2} m v^{2} + \cdots , \qquad \text{(26.20)}
```

and in the nonrelativistic limit the rest energy $`m`$ is much larger than the rest. We isolate this big piece with the transformation

<a id="eq-26.21"></a>

```math
\phi = e^{- i m t} \, \Phi , \qquad \chi = e^{- i m t} \, X . \qquad \text{(26.21)}
```

$`e^{- i m t}`$ is the part that oscillates fast in time; $`\Phi`$ and $`X`$ contain only the low-energy part, which is slow in time: $`\partial_{t} \Phi \sim m v^{2} \, \Phi`$ and $`\partial_{t} X \sim m v^{2} \, X`$.

Inserting [(26.21)](#eq-26.21) into [(26.18)](#eq-26.18), and introducing the notation $`\vec{\pi} = \vec{p} + e \vec{A}`$, we find

<a id="eq-26.22"></a>

```math
\begin{aligned} i \partial_{t} \Phi &= \vec{\sigma} \cdot \vec{\pi} \, X + e A^{0} \Phi , &&\text{[1]} \\ i \partial_{t} X &= - 2 m X + \vec{\sigma} \cdot \vec{\pi} \, \Phi + e A^{0} X . &&\text{[2]} \end{aligned} \qquad \text{(26.22)}
```

The mass terms of the two equations have opposite signs: after the piece $`e^{- i m t}`$ is taken out, the mass term cancels in the first equation and adds up to $`- 2 m`$ in the second.

Now look at the size of each term in [2]. $`i \partial_{t} X`$ is of order $`m v^{2} X`$, $`- 2 m X`$ of order $`m X`$, and $`e A^{0} X`$ of order $`m v^{2} X`$. We do not know the relative size of $`X`$ and $`\Phi`$, but of the three terms with $`X`$ the term $`- 2 m X`$ dominates over the other two, which can be dropped in the nonrelativistic limit:

<a id="eq-26.23"></a>

```math
\text{[2]} \;\overset{\text{NR}}{\Longrightarrow}\; - 2 m X + \vec{\sigma} \cdot \vec{\pi} \, \Phi = 0 \quad \Longrightarrow \quad X = \frac{1}{2 m} \, \vec{\sigma} \cdot \vec{\pi} \, \Phi . \qquad \text{[3]} \qquad \text{(26.23)}
```

So $`X`$ is no longer an independent field: it is expressed in terms of $`\Phi`$. Plugging [3] into [1] gives a Schrödinger equation for $`\Phi`$:

<a id="eq-26.24"></a>

```math
i \partial_{t} \Phi = \frac{( \vec{\sigma} \cdot \vec{\pi} )^{2}}{2 m} \, \Phi + e A^{0} \Phi . \qquad \text{(26.24)}
```

Now every term is of the same order: the left side is of order $`m v^{2}`$; upstairs $`\vec{\pi}`$ is of order $`m v`$, so the first term on the right is of order $`m^{2} v^{2} / m = m v^{2}`$; and $`e A^{0} \sim m v^{2}`$. Everything is nonrelativistic and of the same order.

**26.7.3 The Pauli Term**

<sup>[▶ 1:07:58](https://www.youtube.com/watch?v=5sQRaJTogZw&t=4078s)</sup>

What is the meaning of $`( \vec{\sigma} \cdot \vec{\pi} )^{2}`$? Writing it out, and remembering that $`\pi^{i}`$ and $`\pi^{j}`$ are operators, so their order must be kept,

<a id="eq-26.25"></a>

```math
\begin{aligned} ( \vec{\sigma} \cdot \vec{\pi} )^{2} &= \sigma^{i} \pi^{i} \sigma^{j} \pi^{j} = ( \delta_{i j} + i \epsilon_{i j k} \sigma^{k} ) \, \pi^{i} \pi^{j} \\ &= \vec{\pi}^{2} + \frac{i}{2} \epsilon_{i j k} \sigma^{k} \, [ \pi^{i} , \pi^{j} ] \\ &= \vec{\pi}^{2} + e \, \vec{\sigma} \cdot \vec{B} . \end{aligned} \qquad \text{(26.25)}
```

The first term gives $`\vec{\pi}^{2}`$; in the second, the antisymmetry of $`\epsilon_{i j k}`$ in $`i j`$ lets us write $`\pi^{i} \pi^{j}`$ as half the commutator. The commutator is easy to calculate:

<a id="eq-26.26"></a>

```math
[ \pi^{i} , \pi^{j} ] = [ - i \partial_{i} + e A_{i} , - i \partial_{j} + e A_{j} ] = - i e F_{i j} , \qquad \frac{1}{2} \epsilon_{i j k} F_{i j} = B_{k} . \qquad \text{(26.26)}
```

So $`\tfrac{i}{2} \epsilon_{i j k} \sigma^{k} ( - i e F_{i j} ) = e B_{k} \sigma^{k} = e \, \vec{\sigma} \cdot \vec{B}`$, which gives the last line of [(26.25)](#eq-26.25). We are essentially done: the Schrödinger equation is $`i \partial_{t} \Phi = H \Phi`$ with

<a id="eq-26.27"></a>

```math
H = \frac{( \vec{p} + e \vec{A} )^{2}}{2 m} + \frac{e}{2 m} \, \vec{\sigma} \cdot \vec{B} + e A^{0} . \qquad \text{(26.27)}
```

The first and last terms are precisely what one gets by coupling the Schrödinger equation to the electromagnetic field: $`\vec{p} + e \vec{A}`$ for the vector potential, and $`e A^{0}`$. But there is an additional term, called the **Pauli term**. A particle with a magnetic moment $`\vec{\mu}`$ has the energy $`- \vec{\mu} \cdot \vec{B}`$ in a magnetic field. Comparing,

<a id="eq-26.28"></a>

```math
H_{\text{mag}} = - \vec{\mu} \cdot \vec{B} = \frac{e}{2 m} \, \vec{\sigma} \cdot \vec{B} \quad \Longrightarrow \quad \vec{\mu} = - \frac{e}{2 m} \cdot 2 \cdot \frac{\vec{\sigma}}{2} , \qquad g = 2 . \qquad \text{(26.28)}
```

Comparing with [(26.10)](#eq-26.10), $`g`$ is exactly $`2`$. So the Dirac equation contains the information that the electron has a magnetic moment.

From the questions:

- Every fermion described by the Dirac equation has $`g = 2`$ in this sense. But the corrections, such as the $`0.0011597`$ of [(26.12)](#eq-26.12), are different for different fermions, because different fermions have different interactions, which change the vertex differently; for example the muon and the electron differ.
- At high speeds one can no longer separate the spin contribution from the orbital angular momentum: relativistically they mix. Only in the nonrelativistic case can one isolate the magnetic moment like this, and one normally speaks of magnetic moments in a nonrelativistic situation.

<a id="s-26-8"></a>

## 26.8 The Anomalous Magnetic Moment

<sup>[▶ 1:16:42](https://www.youtube.com/watch?v=5sQRaJTogZw&t=4602s)</sup>

Including the vertex correction, Schwinger found a small correction to $`g = 2`$. Writing

<a id="eq-26.29"></a>

```math
g = 2 \, ( 1 + F ) , \qquad F = \frac{\alpha}{2 \pi} + a_{2} \left( \frac{\alpha}{2 \pi} \right)^{2} + a_{3} \left( \frac{\alpha}{2 \pi} \right)^{3} + a_{4} \left( \frac{\alpha}{2 \pi} \right)^{4} + \cdots , \qquad \text{(26.29)}
```

the first correction, which Schwinger calculated in **1948**, is $`\alpha / 2 \pi`$. It is proportional to $`\alpha`$ because the vertex correction has two more factors of $`e`$ (one at each end of the extra photon line), and $`e^{2}`$ goes with $`\alpha`$; the very hard calculation gives the number $`1 / 2 \pi`$. It agreed very well with experiment, and was a real theoretical triumph at the time.

Then people calculated higher orders. The next order must be proportional to $`\alpha^{2}`$, parametrized as $`a_{2} ( \alpha / 2 \pi )^{2}`$, where $`a_{2}`$ is again a single number found by a much more complicated calculation: at this order there are **7 diagrams**. It was calculated in **1957** (there is a story behind it: at the beginning it was calculated wrong). This was important at the time, as a check of QED, because the experimental accuracy had reached the level at which this number could be compared. The next coefficient $`a_{3}`$ involves **72 diagrams**; it took two physicists **25 years** to calculate it, finally in **1996**. $`a_{4}`$ involves **891 diagrams** in QED alone, and was calculated with computers. One can do the same for the muon. At a certain level one also has to include contributions from other interactions, not just QED (the weak interactions, etc.).

The reason for calculating this number to such high accuracy is that $`F`$ can be measured experimentally to very high accuracy: it is one of the most accurately measured numbers in physics, to an accuracy of order $`10^{- 12}`$ (on the board: "$`F \sim 10^{- 12}`$"). The theoretical calculation cannot quite reach this level of accuracy, but the agreement is still very, very good. QED describes nature very, very well.

This was the last lecture of the course: the end of the first part of the journey into quantum field theory.

---

[← Lecture 25 Notes](28a-lecture-25-notes.md) · [Contents](00-contents.md) · [Lecture 26: transcript](29-lecture-26-quantum-fluctuations-and-renormalization.md)
