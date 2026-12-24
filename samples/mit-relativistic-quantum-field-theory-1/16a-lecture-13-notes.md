<!-- pdf2md:added -->
[← Lecture 12 Notes](15a-lecture-12-notes.md) · [Contents](00-contents.md) · [Lecture 13: transcript](16-lecture-13-introducing-the-dirac-equation.md) · [Lecture 14 Notes →](17a-lecture-14-notes.md)

---

# Lecture 13 Notes

<sup>Lecture 13 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=dTrZaojMiy4), the text between them is rewritten from the [transcript](16-lecture-13-introducing-the-dirac-equation.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-13-mar-20-2023"></a>Lecture 13 (Mar. 20, 2023)

_Review of the calculation of scattering amplitudes from Feynman diagrams; the Dirac equation: its derivation and basic properties, gamma matrices and their properties, spinors, the Dirac equation for massless spinors, representations of the gamma matrices, the concept of Lorentz covariance._

<a id="s-13-1"></a>

## 13.1 Recap: Scattering Amplitudes from the LSZ Theorem

<sup>[▶ 0:10](https://www.youtube.com/watch?v=dTrZaojMiy4&t=10s)</sup>

At the end of the last lecture we discussed the LSZ theorem, which tells us how to obtain scattering amplitudes from time-ordered correlation functions. Suppose we want the scattering amplitude $`M_{\alpha \to \beta}`$ from an initial state $`\alpha`$ to a final state $`\beta`$, with

<a id="eq-13.1"></a>

```math
\alpha = ( - p_{1} , \cdots , - p_{m} ) , \qquad \beta = ( p_{m + 1} , \cdots , p_{n} ) . \qquad \text{(13.1)}
```

We take the momentum-space correlation function with $`n`$ points, one for each external momentum, and take the on-shell limit. In this limit it goes to the product of the external propagators times the scattering amplitude,

<a id="eq-13.2"></a>

```math
G_{n} ( p_{1} , \cdots , p_{n} ) \; \xrightarrow{\ \text{on-shell} \ } \; \prod_{i = 1}^{n} \frac{\sqrt{Z}}{p_{i}^{2} + m^{2} - i \epsilon} \; M_{\alpha \to \beta} . \qquad \text{(13.2)}
```

The delta function of momentum conservation has been stripped off on both sides; of course the momentum has to be conserved,

> [!NOTE]
> **Note by Claude.** [(13.2)](#eq-13.2) is as on the board, with $`\sqrt{Z} / ( p_{i}^{2} + m^{2} - i \epsilon )`$ for each leg. The [lecture 12 notes](15a-lecture-12-notes.md#eq-12.16) write the same factor with the $`- i`$ of this course's propagator, $`- i \sqrt{Z} / ( p_{i}^{2} + m^{2} - i \epsilon )`$, and say why in the note there; the two differ by $`( - i )^{n}`$, which is $`1`$ for $`n = 4`$.

<a id="eq-13.3"></a>

```math
p_{1} + \cdots + p_{n} = 0 . \qquad \text{(13.3)}
```

The on-shell limit is

<a id="eq-13.4"></a>

```math
p_{\alpha}^{0} \to - \omega_{\vec{p}_{\alpha}} , \qquad p_{\beta}^{0} \to \omega_{\vec{p}_{\beta}} , \qquad \text{(13.4)}
```

for the momenta $`p_{\alpha}`$ that belong to the initial state and the momenta $`p_{\beta}`$ that belong to the final state. This is how the initial state is told from the final state. A correlation function does not distinguish them: it is a function of some arbitrary momenta. In a scattering amplitude the momenta are on shell, and we take the initial momenta to the negative root and the final momenta to the positive root. Since $`\alpha`$ consists of $`- p_{1} , \cdots , - p_{m}`$, the particles of the initial state then have positive energy.

According to [(13.2)](#eq-13.2), the correlation function and the scattering amplitude differ by the product of the external propagators: the scattering amplitude corresponds to the correlation function with all external propagators stripped off. So to compute a scattering amplitude we take the Feynman diagrams that we used for the correlation functions, and

<a id="eq-13.5"></a>

```math
\text{scattering amplitude} = \text{sum over truncated, on-shell, connected diagrams} . \qquad \text{(13.5)}
```

**Truncated** means that the external propagators are not included, and the external momenta are taken **on shell**. Since we are interested only in processes in which all particles take part in the scattering, we also consider only the **connected** diagrams. This is a simplification: there are fewer diagrams, and simpler expressions, than in the calculation of the correlation functions themselves.

Two things remain to be explained.

**13.1.1 The Sign Convention**

<sup>[▶ 5:57](https://www.youtube.com/watch?v=dTrZaojMiy4&t=357s)</sup>

We go back to the definition of the momentum-space correlation function. It is the Fourier transform of the coordinate-space correlation function,

<a id="eq-13.6"></a>

```math
G_{n} ( p_{1} , \cdots , p_{n} ) = \int d^{4} x_{1} \cdots d^{4} x_{n} \; e^{- i p_{1} \cdot x_{1} + \cdots - i p_{n} \cdot x_{n}} \, \langle 0 | T \phi ( x_{1} ) \cdots \phi ( x_{n} ) | 0 \rangle . \qquad \text{(13.6)}
```

We go from $`\alpha`$ to $`\beta`$, so the fields that correspond to the initial state should act to the right. Consider one of them, acting on the vacuum on the right, with its Fourier transform:

<a id="eq-13.7"></a>

```math
\int d^{4} x \; e^{- i p \cdot x} \, \phi ( x ) | 0 \rangle , \qquad \phi ( x ) | 0 \rangle \; \longrightarrow \; | k \rangle \, e^{- i k \cdot x} , \qquad k = ( \omega_{\vec{k}} , \vec{k} ) . \qquad \text{(13.7)}
```

Recall the mode expansion: $`\phi`$ contains $`a`$ and $`a^{\dagger}`$. The $`a`$ piece acting on $`| 0 \rangle`$ gives zero, so only the $`a^{\dagger}`$ piece survives, and it comes multiplied by $`e^{- i k \cdot x}`$, where $`k`$ is the on-shell momentum. Doing the Fourier transform, we find

<a id="eq-13.8"></a>

```math
p = - k , \qquad p^{0} = - \omega_{\vec{k}} . \qquad \text{(13.8)}
```

This is the minus sign in [(13.1)](#eq-13.1), and it is where the sign for the initial state in [(13.4)](#eq-13.4) comes from.

For the final state it is the same thing with the field acting on the vacuum on the left,

<a id="eq-13.9"></a>

```math
\int d^{4} x \; \langle 0 | \phi ( x ) \, e^{- i p \cdot x} , \qquad \langle 0 | \phi ( x ) \; \longrightarrow \; \langle k | \, e^{i k \cdot x} . \qquad \text{(13.9)}
```

Now it is the $`a`$ part that acts on the left, and the Fourier transform gives

<a id="eq-13.10"></a>

```math
p = k , \qquad p^{0} = \omega_{\vec{k}} . \qquad \text{(13.10)}
```

So the sign is decided by whether the field acts on the initial state or on the final state.

From the questions:

- The time ordering in [(13.6)](#eq-13.6) matters for the derivation of the theorem, of course. For this argument it does not: all that is used is that a field of the initial state acts to the right.
- The argument is not restricted to the free scalar theory. It can be made for the full interacting theory, because at times $`\pm \infty`$ everything reduces to free particles.

**13.1.2 Truncating the External Propagators**

<sup>[▶ 12:10](https://www.youtube.com/watch?v=dTrZaojMiy4&t=730s)</sup>

For the diagram with a single vertex, with momenta $`- p_{1}`$, $`- p_{2}`$ coming in and $`p_{3}`$, $`p_{4}`$ going out (the first diagram of Figure 13.1), the scattering amplitude is just

<a id="eq-13.11"></a>

```math
- i \lambda , \qquad \text{(13.11)}
```

because all the external propagators are thrown away.

![Figure 13.1](images/notes-lec13-fig1.svg)

_Figure 13.1: The vertex diagram with its value $`- i \lambda`$, and below it diagrams with loops attached to a single external leg (in each of them the loops touch the leg at one point). The diagrams of the lower row are not included in a scattering amplitude (board at ▶ 15:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 15:00](images/notes-lec13-fig1.png)

</details>

Truncating the external propagators also means that we throw away diagrams like those in the lower row of Figure 13.1, however complicated, as long as what is added happens on one external leg only. Such diagrams are only corrections to an external propagator. All they do is modify the properties of the external propagator, and the only way they can modify it is by an overall constant. This is what the constant $`Z`$ in [(13.2)](#eq-13.2) corresponds to: $`Z`$ captures all these corrections. Since the external propagators have been truncated, we do not need to worry about them. $`Z`$ has an expansion,

<a id="eq-13.12"></a>

```math
Z = 1 + \mathcal{O} ( \lambda ) + \cdots , \qquad \text{(13.12)}
```

so at leading order $`Z`$ does not contribute and can be set to $`1`$. At higher orders $`Z`$ makes a contribution, which is taken into account separately; there is no need to calculate those diagrams as part of the amplitude.

We will not go into the details of $`Z`$. How to calculate it is a subject of QFT II. For our purposes it is not important.

![Figure 13.2](images/notes-lec13-fig2.svg)

_Figure 13.2: $`Z = 1 + \mathcal{O} ( \lambda ) + \cdots`$ and diagrams that correct the propagator of a single particle (board at ▶ 19:00)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 19:00](images/notes-lec13-fig2.png)

</details>

From the questions:

- Any number of such corrections, on any number of legs, is dropped, as long as each of them concerns only one external leg.
- When we calculate the $`n`$-point function itself, all these diagrams have to be included. For a scattering amplitude they are not needed, because there we literally divide by the external propagators, and all these diagrams only give corrections to the external propagators, which are included in the constant $`Z`$.
- $`Z`$ is the same for different processes, and it does not depend on the momenta: such corrections do not change the momentum. It is different for different kinds of particles. Here there is only one kind of particle, so there is one $`Z`$.
- The physical interpretation of $`Z`$ is self-interaction. In an interacting theory a particle can interact with itself: when it propagates, it interacts with its own virtual particles (Figure 13.2). The line is the real external particle; what runs in a loop can be imagined as a virtual particle that comes out of the vacuum. This interaction affects the propagation. It can change the overall factor, by $`Z`$, and it can also change the mass; that, too, is a subject of QFT II.

<a id="s-13-2"></a>

## 13.2 Dirac Theory: History

<sup>[▶ 19:14](https://www.youtube.com/watch?v=dTrZaojMiy4&t=1154s)</sup>

This concludes our discussion of interacting theories (Chapter 3 of the course). We used only the scalar theory, but the technique is the same for any theory; different theories differ in the details. We now have the basic tools for dealing with any interacting theory. The goal of this course is to be able to calculate, in the end, interactions in quantum electrodynamics, and for that we need some more preparation. We have described scalars and how they interact. Now we discuss how to describe fermions. This is Chapter 4, **Dirac theory**.

First, a little history. Soon after quantum mechanics was proposed by Schrödinger, Heisenberg and others, people tried to generalize it to the relativistic situation. The first attempt at a wave equation for relativistic particles was the **Klein–Gordon equation** (1926), which we discussed before. Interpreted as a wave equation, it suffers from two difficulties:

1. One cannot define a positive-definite probability.
2. It has negative-energy states.

As we discussed before, there is a more fundamental reason why relativistic quantum mechanics does not make sense. But in the late 1920s people did not realize that; they looked at these difficulties and thought that they were technical ones. Dirac set out to overcome them, and in 1928 he came up with the **Dirac equation**. He concluded that the Klein–Gordon equation has these problems because it is of second order in the time derivative, and he speculated that with an equation of first order in the time derivative, like the Schrödinger equation, both problems might be solved.

It turns out that the Dirac equation solves the first problem but does not really solve the second. And again, for the more fundamental reasons, it cannot be interpreted as a wave equation of relativistic quantum mechanics. The Dirac equation should be interpreted as a field theory: nowadays we say that it gives **the field theory for spin-$`\tfrac{1}{2}`$ particles**.

Dirac did not know this. He discovered this beautiful theory for the wrong motivation. This happens over and over again in physics: great discoveries are often made for the wrong motivations. The key is that if you are good enough, you find something new, and that something new will be useful. The Dirac theory is a prime example. It is one of the most beautiful equations in mathematical physics, and it describes electrons, so it is not only beautiful but also useful.

<a id="s-13-3"></a>

## 13.3 The Dirac Equation

<sup>[▶ 24:30](https://www.youtube.com/watch?v=dTrZaojMiy4&t=1470s)</sup>

We first introduce the Dirac equation and then discuss its covariance (Section 4.1 of the course, "Dirac equation and its covariance").

**13.3.1 A First-Order Equation**

<sup>[▶ 25:37](https://www.youtube.com/watch?v=dTrZaojMiy4&t=1537s)</sup>

The best way to introduce the Dirac equation is still Dirac's original motivation: we want to find a first-order equation that is Lorentz covariant. The goal is to write down an equation like the Schrödinger equation, of first order in the time derivative,

<a id="eq-13.13"></a>

```math
i \partial_{t} \psi = H \psi , \qquad \text{(13.13)}
```

but one that is **Lorentz covariant**. Lorentz covariant means that the equation has the same form when we go to a different Lorentz frame: different observers, in different laboratories, see the same equation.

A Lorentz transformation transforms $`t`$ into $`\vec{x}`$. So we conclude immediately that $`H`$ must be of first order in the spatial derivatives. The most general form is then

<a id="eq-13.14"></a>

```math
H = \vec{\alpha} \cdot ( - i \nabla ) + m \beta . \qquad \text{(13.14)}
```

The gradient is a vector with three components and has to be contracted with something, which we call $`\vec{\alpha}`$; the $`i`$ is there for convenience. Besides, one can at most add a constant, which for historical reasons we write as $`m`$ times $`\beta`$.

Looking at this form, one would say that it does not make any sense. $`\vec{\alpha}`$ and $`\beta`$ have to be some kind of constants. But then [(13.13)](#eq-13.13) **cannot be Lorentz covariant, not even rotationally invariant, if $`\vec{\alpha}`$ and $`\beta`$ are constants and $`\psi`$ is an ordinary function**: the derivative is not contracted with anything that carries an index. Writing out $`\alpha_{x} \partial_{x} + \alpha_{y} \partial_{y} + \alpha_{z} \partial_{z}`$, one easily convinces oneself that this is not symmetric under rotations of $`x`$, $`y`$, $`z`$ when the $`\alpha`$'s are some constants.

This idea surely came to many people who looked for a Lorentz-covariant first-order equation; after five minutes one realizes that it is not possible. It is so simple, and it is just not possible. But Dirac made it work.

**13.3.2 Dirac's Idea: Matrices**

<sup>[▶ 29:39](https://www.youtube.com/watch?v=dTrZaojMiy4&t=1779s)</sup>

It was a stroke of genius, because there was nothing like this before, even from a mathematical point of view; it was purely imaginative. When Einstein wrote down his theory, one can still trace some clues. This one came out of Dirac's mind like music. He reasoned: if constants do not work, let us **take $`\vec{\alpha}`$ and $`\beta`$ to be matrices**, say $`n \times n`$ matrices. For [(13.13)](#eq-13.13) to make sense, $`\psi`$ then has to be an **$`n`$-component vector**. Even someone who came up with this idea would not imagine that it works, but would say that it will be a mess. Somehow Dirac made it work.

If we want $`H`$ to be Hermitian, we conclude immediately (this is why the factor $`- i`$ was put in [(13.14)](#eq-13.14)) that $`\vec{\alpha}`$ and $`\beta`$ are **Hermitian matrices**: constant Hermitian matrices. $`m`$ is just a constant; a constant can always be taken out of a matrix.

**13.3.3 The Minimal Requirement**

<sup>[▶ 31:58](https://www.youtube.com/watch?v=dTrZaojMiy4&t=1918s)</sup>

If the equation is to be Lorentz covariant, it should at least have relativistic plane waves as solutions; if it does not even have that type of solution, it cannot be covariant. So before we try to see how the equation can be made covariant, we consider this minimal requirement: [(13.13)](#eq-13.13) should have plane-wave solutions with the standard relativistic dispersion relation,

<a id="eq-13.15"></a>

```math
p^{2} = - m^{2} . \qquad \text{(13.15)}
```

A plane wave is labeled by $`p`$, and $`m`$ is then its mass.

We know that the Klein–Gordon equation has such solutions. [(13.13)](#eq-13.13) is a first-order equation; the simplest way to meet the requirement is that its square reduces to the Klein–Gordon equation. To square the equation, we act twice:

<a id="eq-13.16"></a>

```math
\begin{aligned} - \frac{\partial^{2}}{\partial t^{2}} \psi = H^{2} \psi &= \left[ - i ( \vec{\alpha} \cdot \nabla ) + \beta m \right]^{2} \psi \\ &= - \alpha_{i} \alpha_{j} \frac{\partial}{\partial x^{i}} \frac{\partial}{\partial x^{j}} \psi + \beta^{2} m^{2} \psi - i ( \beta \alpha_{i} + \alpha_{i} \beta ) \, m \, \frac{\partial \psi}{\partial x^{i}} . \end{aligned} \qquad \text{(13.16)}
```

In the cross term we have to be careful about the order: $`\beta`$ and the $`\alpha_{i}`$ are not constants but matrices, and they do not necessarily commute. We want the right-hand side to be that of the Klein–Gordon equation, which we wrote before:

<a id="eq-13.17"></a>

```math
- \frac{\partial^{2}}{\partial t^{2}} \psi = - \frac{\partial^{2}}{\partial x_{i}^{2}} \psi + m^{2} \psi \qquad \text{(13.17)}
```

(with $`i`$ summed). If that works, a plane-wave solution with the dispersion relation [(13.15)](#eq-13.15) is guaranteed, because the Klein–Gordon equation has such solutions.

Comparing the two sides, we need:

<a id="eq-13.18"></a>

```math
\begin{aligned} &\text{(1)} \quad \alpha_{i} \alpha_{j} + \alpha_{j} \alpha_{i} = 0 \quad ( i \neq j ) , \\ &\text{(2)} \quad \alpha_{i}^{2} = \beta^{2} = 1 \quad ( \text{no sum over } i ) , \\ &\text{(3)} \quad \beta \alpha_{i} + \alpha_{i} \beta = 0 , \\ &\text{(4)} \quad \alpha_{i}^{\dagger} = \alpha_{i} , \quad \beta^{\dagger} = \beta . \end{aligned} \qquad \text{(13.18)}
```

Condition (1) comes from the second-derivative terms: [(13.17)](#eq-13.17) has only diagonal terms, so the terms with $`i \neq j`$ must vanish (the matrices do not commute, so again the order matters). Condition (2) makes the terms with $`i = j`$ and the mass term agree with [(13.17)](#eq-13.17). Condition (3) makes the term linear in the derivative vanish. Condition (4) is the statement, put here together with the others, that $`\vec{\alpha}`$ and $`\beta`$ must be Hermitian. If all four conditions are satisfied, the equation [(13.13)](#eq-13.13) is guaranteed to have the plane-wave solutions.

**13.3.4 Solutions: 4 × 4 Matrices**

<sup>[▶ 41:40](https://www.youtube.com/watch?v=dTrZaojMiy4&t=2500s)</sup>

Now we just try to find matrices that satisfy these conditions. We have already said that $`1 \times 1`$ matrices, constants, do not work. One can check that $`2 \times 2`$ matrices are not enough, and $`3 \times 3`$ matrices are not enough. With $`4 \times 4`$ matrices one finally finds solutions, in fact an infinite number of them. So we **need at least $`4 \times 4`$ matrices**: $`n`$ has to be $`4`$.

Here is one solution. All entries are to be understood as $`2 \times 2`$ matrices, so that altogether these are $`4 \times 4`$ matrices:

<a id="eq-13.19"></a>

```math
\text{I:} \qquad \beta = \begin{pmatrix} 1_{2 \times 2} & 0 \\ 0 & - 1_{2 \times 2} \end{pmatrix} , \qquad \alpha^{i} = \begin{pmatrix} 0 & \sigma^{i} \\ \sigma^{i} & 0 \end{pmatrix} , \qquad \text{(13.19)}
```

where the $`\sigma^{i}`$ are the Pauli matrices. Here is another solution (the $`1`$ is again a $`2 \times 2`$ matrix):

<a id="eq-13.20"></a>

```math
\text{II:} \qquad \beta = \begin{pmatrix} 0 & 1 \\ 1 & 0 \end{pmatrix} , \qquad \alpha^{i} = \begin{pmatrix} \sigma^{i} & 0 \\ 0 & - \sigma^{i} \end{pmatrix} . \qquad \text{(13.20)}
```

One can check that both of them satisfy all four conditions.

**13.3.5 Spinors**

<sup>[▶ 45:40](https://www.youtube.com/watch?v=dTrZaojMiy4&t=2740s)</sup>

Since $`\vec{\alpha}`$ and $`\beta`$ are $`4 \times 4`$ matrices, $`\psi`$ is a four-component vector,

<a id="eq-13.21"></a>

```math
\psi = \begin{pmatrix} \psi_{1} \\ \vdots \\ \psi_{4} \end{pmatrix} , \qquad \psi_{\alpha} , \quad \alpha = 1 , 2 , 3 , 4 . \qquad \text{(13.21)}
```

For the moment we take the most general situation, in which each $`\psi_{\alpha}`$ is complex. This is a new object. We call it a **spinor**, because we will see later that it describes spin-$`\tfrac{1}{2}`$ particles.

At the beginning this may not be very intuitive; working through it, one gets a feeling for it. There was no clue of such a structure before. It came from nowhere.

From the questions:

- In $`\vec{\alpha} \cdot \nabla \psi`$ the order of operations does not matter. $`\vec{\alpha}`$ is constant, and $`\vec{\alpha}`$ and the gradient do not act on the same space, so the two operations commute. Written out, $`\vec{\alpha} \cdot \nabla = \alpha_{x} \partial_{x} + \alpha_{y} \partial_{y} + \alpha_{z} \partial_{z}`$: each $`\alpha`$ is a matrix that acts on the different components of $`\psi`$, and the derivative acts on all components of $`\psi`$.
- $`\vec{\alpha}`$ has three components $`\alpha_{1}`$, $`\alpha_{2}`$, $`\alpha_{3}`$, and each component is a matrix. Condition (1) does not say that these matrices are diagonal (at this point we do not know their form); it says, for example, that $`\alpha_{1} \alpha_{2} + \alpha_{2} \alpha_{1}`$, as a matrix product, gives zero.
- In [(13.19)](#eq-13.19) and [(13.20)](#eq-13.20), $`\alpha^{i}`$ is a $`4 \times 4`$ matrix. Writing it with $`2 \times 2`$ blocks is only a convenient way of not writing all the components: the single $`4 \times 4`$ matrix is divided into four $`2 \times 2`$ blocks, and each block is specified.
- Taking $`n`$ larger than $`4`$ gives nothing new: one is then not using the matrices in an efficient way, and for physical purposes one can always reduce to $`4`$.
- A wave equation for higher spin, such as $`\tfrac{3}{2}`$ or $`\tfrac{5}{2}`$, can be found by generalizing: once one knows how to do spin $`\tfrac{1}{2}`$, one can build on it.

<a id="s-13-4"></a>

## 13.4 Gamma Matrices

<sup>[▶ 50:19](https://www.youtube.com/watch?v=dTrZaojMiy4&t=3019s)</sup>

**13.4.1 The Dirac Equation in Terms of Gamma Matrices**

For later convenience we introduce a slightly different notation. The equation we have is

<a id="eq-13.22"></a>

```math
i \partial_{t} \psi = - i \vec{\alpha} \cdot \nabla \psi + \beta m \psi . \qquad \text{(13.22)}
```

This is a matrix equation. We multiply both sides by the matrix $`\beta`$ and use $`\beta^{2} = 1`$:

<a id="eq-13.23"></a>

```math
i \beta \, \partial_{t} \psi = - i \beta \alpha^{i} \frac{\partial}{\partial x^{i}} \psi + m \psi . \qquad \text{(13.23)}
```

To make this look nicer, we denote

<a id="eq-13.24"></a>

```math
\gamma^{0} \equiv i \beta , \qquad \gamma^{i} \equiv i \beta \alpha^{i} , \qquad \text{(13.24)}
```

and bring everything to the same side. The first term becomes $`\gamma^{0} \partial_{t}`$, the second $`\gamma^{i} \partial_{i}`$; together they give $`\gamma^{\mu} \partial_{\mu}`$, and the equation takes the form

<a id="eq-13.25"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0 . \qquad \text{(13.25)}
```

This is the form of our **Dirac equation**.

Because of different conventions, such as the signature of the Minkowski metric, the factor $`i`$ is found in different places in different books: some have an $`i`$ in front of the derivative term, some in front of the mass term. In our version there is no $`i`$. This is annoying, but it is a fact of life. This version is the simplest in terms of notation, and it is the convention we use.

In component form, [(13.25)](#eq-13.25) reads

<a id="eq-13.26"></a>

```math
( \gamma^{\mu} )_{\alpha}{}^{\beta} \, \partial_{\mu} \psi_{\beta} - m \psi_{\alpha} = 0 . \qquad \text{(13.26)}
```

Here $`\alpha`$ and $`\beta`$ are indices, not the matrices of the last section. Each $`\gamma^{\mu}`$ is a matrix; altogether these are four equations. $`\beta`$ is summed, because it is repeated, and $`\mu`$ is summed as well. It is an intricate equation, but once one is used to it, it is not that difficult. Some people develop a psychological fear of fermions, because one has to deal with the gamma matrices. But they are beautiful objects once one is used to them.

**13.4.2 The Clifford Algebra**

<sup>[▶ 55:46](https://www.youtube.com/watch?v=dTrZaojMiy4&t=3346s)</sup>

The conditions [(13.18)](#eq-13.18) can also be written in a compact way in terms of the gamma matrices. Conditions (1)–(3) become, with $`\mu`$, $`\nu`$ running from $`0`$ to $`3`$,

<a id="eq-13.27"></a>

```math
\gamma^{\mu} \gamma^{\nu} + \gamma^{\nu} \gamma^{\mu} = 0 \quad ( \mu \neq \nu ) , \qquad ( \gamma^{0} )^{2} = - 1 , \qquad ( \gamma^{i} )^{2} = 1 \qquad \text{(13.27)}
```

(no sum over $`i`$). The square of $`\gamma^{0}`$ is $`- 1`$ because $`\gamma^{0} = i \beta`$ and $`\beta^{2} = 1`$. This can be written more compactly still:

<a id="eq-13.28"></a>

```math
\{ \gamma^{\mu} , \gamma^{\nu} \} = 2 \eta^{\mu \nu} , \qquad \text{(13.28)}
```

where the curly bracket is the anticommutator, $`\{ a , b \} = a b + b a`$. **This is the key equation.** All of [(13.27)](#eq-13.27) is contained in it: for $`\mu \neq \nu`$ the right-hand side is zero; for $`\mu = \nu = 0`$ it gives $`- 1`$; and for $`\mu = \nu = i`$ it gives $`+ 1`$.

When mathematicians later studied this object, they found it beautiful. It is now called a **Clifford algebra**, and any set of four matrices $`\gamma^{\mu}`$ satisfying [(13.28)](#eq-13.28) is called a **representation** of the Clifford algebra.

From condition (4) we find that $`\gamma^{0}`$ is anti-Hermitian and the $`\gamma^{i}`$ are Hermitian,

<a id="eq-13.29"></a>

```math
( \gamma^{0} )^{\dagger} = - \gamma^{0} , \qquad ( \gamma^{i} )^{\dagger} = \gamma^{i} , \qquad \text{(13.29)}
```

or equivalently, in one equation,

<a id="eq-13.30"></a>

```math
( \gamma^{\mu} )^{\dagger} = \gamma^{0} \gamma^{\mu} \gamma^{0} . \qquad \text{(13.30)}
```

**13.4.3 Two Representations**

<sup>[▶ 1:00:38](https://www.youtube.com/watch?v=dTrZaojMiy4&t=3638s)</sup>

From the two solutions for $`\beta`$ and $`\alpha^{i}`$ we can write down explicit gamma matrices. The solution [(13.19)](#eq-13.19) corresponds to

<a id="eq-13.31"></a>

```math
\text{I:} \qquad \gamma^{0} = \begin{pmatrix} i & 0 \\ 0 & - i \end{pmatrix} , \qquad \gamma^{i} = \begin{pmatrix} 0 & i \sigma^{i} \\ - i \sigma^{i} & 0 \end{pmatrix} , \qquad \text{(13.31)}
```

and the solution [(13.20)](#eq-13.20) to

<a id="eq-13.32"></a>

```math
\text{II:} \qquad \gamma^{0} = \begin{pmatrix} 0 & i \\ i & 0 \end{pmatrix} , \qquad \gamma^{i} = \begin{pmatrix} 0 & - i \sigma^{i} \\ i \sigma^{i} & 0 \end{pmatrix} . \qquad \text{(13.32)}
```

Again each entry is a $`2 \times 2`$ matrix. These are two different representations of the algebra [(13.28)](#eq-13.28).

> [!NOTE]
> **Note by Claude.** The lecture leaves the checks to the reader. With [(13.24)](#eq-13.24) and conditions (1)–(3): $`( \gamma^{0} )^{2} = - \beta^{2} = - 1`$; $`( \gamma^{i} )^{2} = - \beta \alpha^{i} \beta \alpha^{i} = \beta^{2} ( \alpha^{i} )^{2} = 1`$; $`\gamma^{0} \gamma^{i} + \gamma^{i} \gamma^{0} = - \beta^{2} \alpha^{i} - \beta \alpha^{i} \beta = - \alpha^{i} + \alpha^{i} = 0`$; and $`\gamma^{i} \gamma^{j} = - \beta \alpha^{i} \beta \alpha^{j} = \alpha^{i} \alpha^{j}`$, so that $`\gamma^{i} \gamma^{j} + \gamma^{j} \gamma^{i} = \alpha^{i} \alpha^{j} + \alpha^{j} \alpha^{i} = 0`$ for $`i \neq j`$. With condition (4), $`( \gamma^{0} )^{\dagger} = - i \beta = - \gamma^{0}`$ and $`( \gamma^{i} )^{\dagger} = - i \alpha^{i} \beta = i \beta \alpha^{i} = \gamma^{i}`$; in [(13.30)](#eq-13.30), $`\gamma^{0} \gamma^{0} \gamma^{0} = - \gamma^{0}`$ and $`\gamma^{0} \gamma^{i} \gamma^{0} = - \gamma^{i} ( \gamma^{0} )^{2} = \gamma^{i}`$. The conventions [(13.28)](#eq-13.28), [(13.30)](#eq-13.30), [(13.25)](#eq-13.25) and the representation II are the ones listed at the head of [problem set 7](51-problem-set-7.md), equations (1)–(3).

From the questions:

- In [(13.26)](#eq-13.26) one index of $`\gamma^{\mu}`$ is written downstairs and one upstairs because the two indices are not symmetric.
- $`\psi`$ has four entries, but it is not a Lorentz four-vector. It lives in a new space, called **spinor space**. How it transforms will be discussed later.
- I and II are not the only representations. There is an infinite number of them; see remark 3 of the next section.

<a id="s-13-5"></a>

## 13.5 Remarks

<sup>[▶ 1:03:15](https://www.youtube.com/watch?v=dTrZaojMiy4&t=3795s)</sup>

**1. The massless case.** Consider $`m = 0`$. The Klein–Gordon equation to which we reduce is then the massless one, with dispersion relation $`p^{2} = 0`$. The original equation becomes

<a id="eq-13.33"></a>

```math
i \partial_{t} \psi = - i \alpha^{i} \frac{\partial}{\partial x^{i}} \psi . \qquad \text{(13.33)}
```

There is no $`m \beta`$ term. The story is the same as before, except that we can forget about $`\beta`$: we need only

<a id="eq-13.34"></a>

```math
\{ \alpha_{i} , \alpha_{j} \} = 0 \quad ( i \neq j ) , \qquad \alpha_{i}^{2} = 1 \qquad \text{(13.34)}
```

for any $`i`$. These conditions can be satisfied by $`2 \times 2`$ matrices. The Pauli matrices anticommute among themselves, and their squares are equal to $`1`$, so we can simply take

<a id="eq-13.35"></a>

```math
\alpha_{i} = \sigma_{i} . \qquad \text{(13.35)}
```

This tells us something important: the equations for a massless particle and for a massive particle are very different. A massive particle needs four components, but a **massless $`\psi`$ can be described using a 2-component vector**,

<a id="eq-13.36"></a>

```math
\psi = \begin{pmatrix} \psi_{1} \\ \psi_{2} \end{pmatrix} , \qquad \text{(13.36)}
```

where again the components are complex. So a massive particle has more degrees of freedom than a massless one. We will elaborate on this later.

**2. A conserved current.** <sup>[▶ 1:07:10](https://www.youtube.com/watch?v=dTrZaojMiy4&t=4030s)</sup> This was Dirac's original motivation. Just as for the Schrödinger equation, one can derive from the Dirac equation a current $`j^{\mu}`$ that satisfies

<a id="eq-13.37"></a>

```math
\partial_{\mu} j^{\mu} = 0 , \qquad \text{(13.37)}
```

with the zeroth component $`j^{0}`$ **positive definite classically**. (The word "classically" is emphasized; we will see later why.) The derivation is left for the problem set (problem 5 of [problem set 7](51-problem-set-7.md)). It is very similar to the derivation of such a current for the non-relativistic Schrödinger equation, because the Dirac equation, in the form in which we started, has the same structure.

**3. The meaning of the different solutions.** <sup>[▶ 1:08:51](https://www.youtube.com/watch?v=dTrZaojMiy4&t=4131s)</sup> There is an infinite number of solutions for $`\vec{\alpha}`$ and $`\beta`$, or for the gamma matrices. What is their meaning?

The Dirac equation is a matrix equation for the four-component vector $`\psi`$. Consider making a basis change in $`\psi`$. In linear algebra this means that we go over to another vector,

<a id="eq-13.38"></a>

```math
\psi \to \psi' = B \psi , \qquad \text{(13.38)}
```

where $`B`$ is a constant, complex, invertible matrix: we take linear superpositions of the different components. If $`\psi`$ satisfies the Dirac equation [(13.25)](#eq-13.25), we multiply that equation by $`B`$ from the left. In the mass term, $`B \psi`$ directly gives $`\psi'`$. In the first term we insert $`B^{- 1} B`$ in front of $`\psi`$:

<a id="eq-13.39"></a>

```math
B \, ( \gamma^{\mu} \partial_{\mu} - m ) \, \psi = ( B \gamma^{\mu} B^{- 1} \, \partial_{\mu} - m ) \, B \psi = 0 . \qquad \text{(13.39)}
```

So $`\psi'`$ satisfies essentially the same equation, but with different gamma matrices:

<a id="eq-13.40"></a>

```math
( \gamma^{\prime \mu} \partial_{\mu} - m ) \psi' = 0 , \qquad \gamma^{\prime \mu} = B \gamma^{\mu} B^{- 1} . \qquad \text{(13.40)}
```

One can easily check that the $`\gamma^{\prime \mu}`$ also satisfy the algebra [(13.28)](#eq-13.28).

A basis transformation should not change the physics. We conclude that **any sets of $`\gamma^{\mu}`$ related by a similarity transformation are equivalent**: they cannot give new physics, since one has only changed the basis.

Now comes a highly non-trivial mathematical statement, which we only quote, because the proof would take too long. One can show, with a little bit of effort, that **under this equivalence relation the representation of [(13.28)](#eq-13.28) is unique**. Any matrices that satisfy [(13.28)](#eq-13.28) are related by a similarity transformation. So they are all physically equivalent; they just correspond to a change of basis.

> [!NOTE]
> **Note by Claude.** On the board this sentence reads "the representation of (∗) is unique"; (∗) is the board's label of [(13.13)](#eq-13.13), and what is meant is the algebra [(13.28)](#eq-13.28), which the board labels (∗∗). The statement is about $`4 \times 4`$ matrices: any two sets of $`4 \times 4`$ matrices that satisfy [(13.28)](#eq-13.28) are related by a similarity transformation.

Different forms of the gamma matrices may still be useful for different purposes; they make the algebra more convenient:

- Representation **I** is convenient for the **non-relativistic limit**. To make the connection with non-relativistic quantum mechanics, it is the most convenient form to use.
- Representation **II** is convenient in the opposite regime, the **ultra-relativistic limit**.

<a id="s-13-6"></a>

## 13.6 Lorentz Covariance: The Scalar Case

<sup>[▶ 1:16:30](https://www.youtube.com/watch?v=dTrZaojMiy4&t=4590s)</sup>

We have introduced the Dirac equation and its structure, but we have not yet shown that it is covariant. We have only shown that it has plane-wave solutions with the standard relativistic dispersion relation. To show that the Dirac equation is covariant, we have to make a Lorentz transformation and show that the equation is the same in every Lorentz frame. There is no time to do that today, but let us recall how Lorentz covariance works in the scalar case.

For a scalar field $`\phi ( x )`$, consider a Lorentz transformation

<a id="eq-13.41"></a>

```math
x^{\mu} \to x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} \, x^{\nu} . \qquad \text{(13.41)}
```

The field transforms as follows: the new field evaluated at the new position is the same as the old field evaluated at the old position,

<a id="eq-13.42"></a>

```math
\phi' ( x' ) = \phi ( x ) , \qquad \text{or} \qquad \phi' ( x ) = \phi ( \Lambda^{- 1} x ) . \qquad \text{(13.42)}
```

Now look at the Klein–Gordon equation,

<a id="eq-13.43"></a>

```math
( \partial^{2} - m^{2} ) \phi ( x ) = 0 . \qquad \text{(13.43)}
```

Covariance means that when we go to the new frame, the equation in the primed coordinates,

<a id="eq-13.44"></a>

```math
( \partial^{\prime 2} - m^{2} ) \phi' ( x' ) = 0 , \qquad \text{(13.44)}
```

has the same form. Indeed the two equations are equivalent: $`\phi' ( x' )`$ is equal to $`\phi ( x )`$, trivially, by definition; and $`\partial^{2}`$ is a Lorentz scalar, so $`\partial^{\prime 2}`$ is equal to $`\partial^{2}`$. So the Klein–Gordon equation is Lorentz covariant: it is the same in any frame.

We want to show that the Dirac equation has the same property. That is much more non-trivial, and again really ingenious, but we will see that it works. We do it next time.

---

[← Lecture 12 Notes](15a-lecture-12-notes.md) · [Contents](00-contents.md) · [Lecture 13: transcript](16-lecture-13-introducing-the-dirac-equation.md) · [Lecture 14 Notes →](17a-lecture-14-notes.md)
