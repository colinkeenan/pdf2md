<!-- pdf2md:added -->
[← Lecture 11 Notes](14a-lecture-11-notes.md) · [Contents](00-contents.md) · [Lecture 12: transcript](15-lecture-12-more-on-perturbation-theory-and-feynman-diagrams.md) · [Lecture 13 Notes →](16a-lecture-13-notes.md)

---

# Lecture 12 Notes

<sup>Lecture 12 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=m4salGLUIBg), the text between them is rewritten from the [transcript](15-lecture-12-more-on-perturbation-theory-and-feynman-diagrams.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-12-mar-15-2023"></a>Lecture 12 (Mar. 15, 2023)

_More on perturbation theory and Feynman diagrams: vacuum diagrams and their cancellation, connected and disconnected diagrams, the statement of the LSZ theorem, scattering amplitudes from truncated, connected diagrams with on-shell external momenta, examples._

<a id="s-12-1"></a>

## 12.1 Recap: Correlation Functions in Perturbation Theory

<sup>[▶ 0:10](https://www.youtube.com/watch?v=m4salGLUIBg&t=10s)</sup>

Recall how we calculate the $`n`$-point function of the interacting theory. It is given by a ratio of two quantities of the free theory,

<a id="eq-12.1"></a>

```math
G_{n} ( x_{1} , \ldots , x_{n} ) = \langle \Omega | \, T \, \underbrace{\phi ( x_{1} ) \cdots \phi ( x_{n} )}_{X} \, | \Omega \rangle = \frac{\langle 0 | \, T ( X e^{i S_{I}} ) \, | 0 \rangle}{\langle 0 | \, T ( e^{i S_{I}} ) \, | 0 \rangle} , \qquad \text{(12.1)}
```

where $`X`$ stands for the product of the fields. We expand the two exponentials in power series. The $`m`$-th order term upstairs has the structure

<a id="eq-12.2"></a>

```math
\frac{i^{m}}{m !} \, \langle 0 | \, T ( X \, \overbrace{S_{I} \cdots S_{I}}^{m} ) \, | 0 \rangle , \qquad \text{(12.2)}
```

and the $`m`$-th order term downstairs is almost identical, except that it has no $`X`$:

<a id="eq-12.3"></a>

```math
\frac{i^{m}}{m !} \, \langle 0 | \, T ( \overbrace{S_{I} \cdots S_{I}}^{m} ) \, | 0 \rangle . \qquad \text{(12.3)}
```

(On the board these two expressions are called $`( * )`$ and $`( * * )`$.) The second can be considered as the special case of the first in which $`X`$ is the identity.

Last time we described how [(12.2)](#eq-12.2) and [(12.3)](#eq-12.3) can be computed using Wick's theorem. In practice we do not do the Wick contractions directly: we first draw Feynman diagrams, and then we convert the diagrams into analytic expressions.

Any diagram contributing to [(12.2)](#eq-12.2) has **$`n`$ external legs**, which come from $`\phi ( x_{1} ) , \ldots , \phi ( x_{n} )`$ in $`X`$, and **$`m`$ vertices**, since each vertex comes from one power of $`S_{I}`$.

Diagrams contributing to [(12.3)](#eq-12.3) have **no** external legs, because there is no $`\phi ( x_{i} )`$ there. That is why they are called **vacuum diagrams**. The denominator of [(12.1)](#eq-12.1) is essentially the case $`X = 1`$: a kind of unnormalized overlap of the vacuum with itself from $`- \infty`$ to $`+ \infty`$. In [problem set 6](49-problem-set-6.md), problem 3 (posted last night), you show yourself, in a calculation that is simple but instructive, that the quantity

<a id="eq-12.4"></a>

```math
\langle 0 | \, T e^{i S_{I}} \, | 0 \rangle , \qquad \text{(12.4)}
```

which comes from summing over all the vacuum diagrams, can be used to calculate the vacuum energy of the interacting theory. Like the vacuum energy of the free theory that we calculated before, it is divergent; this is the formal way to calculate it. How to remove the divergences will not be discussed in this class; it is a subject of QFT II.

<a id="s-12-2"></a>

## 12.2 The Two Steps of a Computation

<sup>[▶ 9:20](https://www.youtube.com/watch?v=m4salGLUIBg&t=560s)</sup>

Let us be a little more explicit about "computed using Feynman diagrams". The computation of [(12.2)](#eq-12.2) or [(12.3)](#eq-12.3) involves two steps.

**(1) Draw all inequivalent Feynman diagrams.** Here we are specific and consider the theory with

<a id="eq-12.5"></a>

```math
S_{I} = - \frac{\lambda}{4 !} \int d^{4} x \, \phi^{4} . \qquad \text{(12.5)}
```

For [(12.2)](#eq-12.2), at $`m`$-th order, we have $`n`$ external points $`x_{1} , x_{2} , \ldots , x_{n}`$ (in coordinate space) and $`m`$ vertices $`y_{1} , y_{2} , \ldots , y_{m}`$. One line comes out of each external point and four legs come out of each vertex, and we need to find all possible ways to connect them. That is what is meant by drawing all inequivalent diagrams; once one starts drawing, it is mechanical.

For [(12.3)](#eq-12.3) there are no $`x`$'s, only the $`m`$ points $`y`$, each with four legs, and we connect all of them together. Because there is no external leg, all legs are contracted and the diagram is always **closed**. That is why vacuum diagrams are sometimes also called **vacuum bubbles**.

**(2) Convert each diagram to an algebraic expression using the Feynman rules**, and then sum all of them. We gave the Feynman rules last time, in coordinate space and in momentum space; either can be used, and they are not repeated here. Once the second step is done, we have a bunch of analytic expressions, and it remains to do the integrals.

**12.2.1 Further Remarks on Step (1)**

<sup>[▶ 14:50](https://www.youtube.com/watch?v=m4salGLUIBg&t=890s)</sup>

(a) Here we consider the very special case in which $`S_{I}`$ consists of the single term $`\phi^{4}`$. In principle $`S_{I}`$ can contain multiple terms; then there are multiple types of vertices. The rule is the same. If $`S_{I}`$ contains, say, two terms, then multiplying out the powers of $`S_{I}`$ in [(12.2)](#eq-12.2) gives many terms, corresponding to the different combinations of the different types of vertices. The diagrams are more complicated, but otherwise everything is identical.

(b) Here we have a single scalar field $`\phi`$, but in principle there can be more than one field. If there are multiple fields, the story is again very much parallel, and the only difference is that the propagator of each field is represented by a different kind of line. For example, for a theory of two scalar fields $`\phi_{1}`$, $`\phi_{2}`$ with

<a id="eq-12.6"></a>

```math
S_{I} \propto \int d^{4} x \, \phi_{1}^{2} \phi_{2}^{2} , \qquad \text{(12.6)}
```

we can use a solid line for the propagator of $`\phi_{1}`$ and a dashed line for the propagator of $`\phi_{2}`$. The interaction vertex then has two solid lines and two dashed lines (Figure 12.1). Other than that, the two steps apply as before: we connect the lines in all possible ways, according to the Feynman rules.

![Figure 12.1](images/notes-lec12-fig1.svg)

_Figure 12.1: Two fields: a solid line for the propagator of the first field, a dashed line for that of the second, and the vertex with two lines of each kind (board at ▶ 18:50)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 18:50](images/notes-lec12-fig1.png)

</details>

**12.2.2 Momentum Space**

<sup>[▶ 19:25](https://www.youtube.com/watch?v=m4salGLUIBg&t=1165s)</sup>

One more point to stress. The momentum space function $`G_{n} ( p_{1} , \ldots , p_{n} )`$ is obtained from $`G_{n} ( x_{1} , \ldots , x_{n} )`$ by a Fourier transform: the Fourier transform of the coordinate space function is $`G_{n} ( p_{1} , \ldots , p_{n} )`$ times a delta function,

<a id="eq-12.7"></a>

```math
( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} ) \, G_{n} ( p_{1} , \ldots , p_{n} ) \quad \longleftrightarrow \quad G_{n} ( x_{1} , \ldots , x_{n} ) . \qquad \text{(12.7)}
```

The $`p_{1} , \ldots , p_{n}`$ are just the momenta that correspond to $`x_{1} , \ldots , x_{n}`$ in the Fourier transform. **They are arbitrary.** They do not have to satisfy any on-shell condition; the only constraint is that the function is non-vanishing only when their sum is zero.

From the questions: the vertices all have four legs because we are specific here and take $`S_{I}`$ to be [(12.5)](#eq-12.5); more general theories are the subject of the remarks (a) and (b).

<a id="s-12-3"></a>

## 12.3 The Two-Point Function and the Cancellation of Vacuum Diagrams

<sup>[▶ 20:45](https://www.youtube.com/watch?v=m4salGLUIBg&t=1245s)</sup>

We now have a way to calculate the diagrams both upstairs and downstairs, and then we just do the expansion. Let us summarize the example of last time, the two-point function $`G_{2} ( x_{1} , x_{2} )`$, now using diagrams only (Figure 12.2; to save effort we do not label the end points $`x_{1}`$, $`x_{2}`$ from now on).

**Upstairs.** At lowest order there is a single line from $`x_{1}`$ to $`x_{2}`$. At the next order we bring down one power of $`S_{I}`$, a vertex with four legs, and there are two possibilities. Either the line from $`x_{1}`$ to $`x_{2}`$ is still there and the vertex is contracted with itself: the line times a figure-eight. Or the external points are contracted with the vertex: the line with a loop on it. Then come the terms of order $`\lambda^{2}`$.

**Downstairs.** We have $`1`$, and then a single $`S_{I}`$, whose only contraction is the figure-eight, plus terms of order $`\lambda^{2}`$.

Each vertex carries a factor of the parameter $`\lambda`$, which is considered to be small. Downstairs we thus have $`1`$ plus a power series in $`\lambda`$, and we can do the Taylor expansion to bring it upstairs, as we did before. To first order in $`\lambda`$ this gives: the line; the line times the figure-eight; the same term again with a minus sign, which comes from bringing the figure-eight of the denominator upstairs, where it multiplies the line; and the line with a loop. Everything else is of order $`\lambda^{2}`$ (for example the figure-eight from the denominator multiplying one of the first-order terms upstairs), and since we have neglected terms of order $`\lambda^{2}`$ both upstairs and downstairs, we do not worry about it. As we discussed before, the second and the third term cancel. In the end, up to order $`\lambda`$, there are just two diagrams: the line, and the line with a loop.

![Figure 12.2](images/notes-lec12-fig2.svg)

_Figure 12.2: The two-point function to first order: below left, the ratio of the diagrams upstairs and downstairs; right, its expansion, with the two terms that cancel struck out, and the result. The two lines at the top left belong to (12.7) (board at ▶ 24:50)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 24:50](images/notes-lec12-fig2.png)

</details>

This is much simpler than what we did the first time, and the calculation is much easier.

**12.3.1 The Same Cancellation, Written Differently**

<sup>[▶ 25:55](https://www.youtube.com/watch?v=m4salGLUIBg&t=1555s)</sup>

Alternatively, we can take a common factor out of the first two terms upstairs and write them as the line times ($`1`$ plus the figure-eight); then comes the line with a loop, plus $`\mathcal{O} ( \lambda^{2} )`$. Downstairs we have $`1`$ plus the figure-eight, plus $`\mathcal{O} ( \lambda^{2} )`$. Now one sees directly that the two factors "$`1`$ plus figure-eight" cancel (Figure 12.3). We do not have to worry about the line with a loop, because when it is multiplied by the figure-eight it gives a higher order.

![Figure 12.3](images/notes-lec12-fig3.svg)

_Figure 12.3: The vacuum diagram cancels as a common factor of numerator and denominator (board at ▶ 27:55)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 27:55](images/notes-lec12-fig3.png)

</details>

The reason for doing this in two different ways is that **this cancellation is not an accident. It happens to all orders.**

**12.3.2 To All Orders**

<sup>[▶ 27:41](https://www.youtube.com/watch?v=m4salGLUIBg&t=1661s)</sup>

Call the numerator of [(12.1)](#eq-12.1) $`U_{n}`$ and the denominator $`U_{0}`$. By definition, $`U_{n}`$ is the sum over all Feynman diagrams with $`n`$ external legs, and $`U_{0}`$ is the sum over all Feynman diagrams with zero external legs. Then one can show, to all orders, that the denominator always cancels:

<a id="eq-12.8"></a>

```math
G_{n} \equiv \frac{U_{n}}{U_{0}} = \text{sum over all diagrams with } n \text{ external legs, but without any vacuum bubbles} . \qquad \text{(12.8)}
```

> [!NOTE]
> **Note by Claude.** The board reads "but with any vacuum bubbles"; "without" is what is said, and it is the statement to be proved in [problem set 6](49-problem-set-6.md), problem 4.

What "without any vacuum bubbles" means: the diagram that is a straight propagator times a figure-eight **contains a vacuum bubble**, a vacuum diagram as a factor. The line with a loop does not; it is connected to itself. Similarly, at the next order, the diagram we discussed last time that is a propagator times a closed diagram with two vertices (drawn on the board as a line times a circle with two more lines across it) is a diagram with a vacuum bubble, because it has a part without any external legs. Such diagrams do not arise in the ratio. When we calculate the ratio we can forget about them, and directly write down the diagrams without vacuum bubbles. That greatly simplifies life.

If one thinks about it a little, one sees that the cancellation is generic and works to all orders. The thinking process is quite instructive, so it is left as homework ([problem set 6](49-problem-set-6.md), problem 4). Peskin has a part that tries to explain this cancellation; that discussion is not great, but one can still read it and get the main idea. Once one has the idea, it is not difficult to see, and it is illuminating.

From the questions:

- In the vertex of Figure 12.1 it does not matter how the lines are drawn or in which order: up and down, left and right do not mean anything here, because the fields are ordinary fields and commute. (In QFT II there are situations in which the fields are matrices, and then the order becomes important.)
- Pulling out the common factor does not disturb the counting of orders: the whole factor is cancelled, and the terms of order $`\lambda^{2}`$ do not matter at this order. One can convince oneself without any diagrams, with a ratio of two series of the form $`1 + a \lambda + \cdots`$.
- The cancellation has a physical interpretation. The vacuum diagrams are a pure vacuum process and come from the normalization of the state; once the states are normalized, they should not contribute to the correlation functions.

<a id="s-12-4"></a>

## 12.4 Examples: The Two- and Four-Point Functions to Order λ²

<sup>[▶ 34:50](https://www.youtube.com/watch?v=m4salGLUIBg&t=2090s)</sup>

Let us put this into practice.

**12.4.1 The Two-Point Function to Order λ²**

The terms up to order $`\lambda`$ we have found already. At order $`\lambda^{2}`$ we drew a bunch of diagrams last time; we only need to keep those that do not include vacuum bubbles (Figure 12.4, top left). They are: the line with a loop that carries a second loop; the line that passes through a circle; and the line with two loops, one after the other (one of the three had been forgotten last time). That is all. Last time we drew many more diagrams, but we do not need to worry about the others.

![Figure 12.4](images/notes-lec12-fig4.svg)

_Figure 12.4: Top left, two rows: the two-point function to second order. Bottom left, two rows, continued to the right of the dividing line: diagrams of the four-point function (board at ▶ 38:25)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 38:25](images/notes-lec12-fig4.png)

</details>

**12.4.2 The Four-Point Function**

<sup>[▶ 36:15](https://www.youtube.com/watch?v=m4salGLUIBg&t=2175s)</sup>

For the four-point function there are now far fewer diagrams to consider (Figure 12.4, bottom left and right).

- At zeroth order there is the contribution of the free theory: the four external points are contracted among themselves in pairs, in three ways.
- At first order in $`\lambda`$ there is the vertex whose four $`\phi`$'s are contracted with the four external $`\phi`$'s, one each. There are also diagrams such as a line with a loop next to a plain line. (Not all diagrams are shown.) These are not vacuum bubbles.
- At order $`\lambda^{2}`$ there are, among others, the three diagrams in which two vertices are joined by two propagators and each vertex has two external legs (they were chosen because you are going to do some of them in [problem set 6](49-problem-set-6.md), problem 2); the diagram of two separate lines with a loop on each; and the vertex with a loop on one of its legs. There are still more diagrams to this order.

Again it is mechanical. With a little bit of patience, there is no mystery here.

**12.4.3 Notes**

<sup>[▶ 38:40](https://www.youtube.com/watch?v=m4salGLUIBg&t=2320s)</sup>

**1)** The diagrams, and with them the full $`G_{n}`$, separate into two types:

<a id="eq-12.9"></a>

```math
G_{n} = G_{n}^{\text{(connected)}} + G_{n}^{\text{(disconnected)}} . \qquad \text{(12.9)}
```

**Connected diagrams** are, as the name says, diagrams in which all the external legs are connected within a single diagram. In Figure 12.4, the vertex with four legs, the three diagrams with two vertices joined by two propagators, and the vertex with a loop on a leg are connected. In **disconnected diagrams** the external legs are separated into sub-diagrams: the diagram is a product of sub-diagrams. The three free diagrams and the diagrams with two separate lines are disconnected. We will argue later ([Section 12.7](#s-12-7)) that the disconnected diagrams are not interesting; only the connected diagrams are. For the moment we just define them.

**2)** To emphasize it again: **the external $`p_{i}`$ are general.** In momentum space, each external line is assigned a momentum $`p_{i}`$ from the Fourier transform; for the vertex with four legs these are $`p_{1} , p_{2} , p_{3} , p_{4}`$. In principle each of them can be anything.

From the questions:

- There is no trick for making sure that all diagrams have been counted. The only trick is patience: one goes through all the possibilities, and since there is a finite number of them, it can always be done.
- There is no general formula for the number of diagrams at each order. There is only a trend: at $`m`$-th order there are roughly $`m !`$ diagrams. At fourth or fifth order that is already a lot (the problem sets will not ask for the fourth order).
- The growth of the number of Feynman diagrams implies something deep. If the number of diagrams at $`m`$-th order grows like $`m !`$, then the $`m`$-th order contribution also grows like $`m !`$, and so the perturbation series in $`\lambda`$ is not convergent. It is only an **asymptotic series**. Heuristically, this is a series whose higher order terms become smaller and smaller for a while and then grow again. If one does not go to too high an order, it is quite reliable and the errors can be bounded: the first few orders are a reliable approximation to the true answer. For many physical purposes that is enough.
- Whether the interaction is $`\phi^{4}`$, or a series of terms, depends on the specific theory. For an interaction $`\phi^{n}`$, what changes is the number of legs of the vertex. As a toy model one can write down whatever theory one wants, also a non-polynomial one; but the theories discovered in nature so far are all polynomial.
- How does one apply this to a physical problem and know what the interaction is? We now see how to get from here to the scattering amplitude. The scattering amplitude can be measured in experiments, and from it one tries to deduce the action.

This concludes our discussion of calculating the time-ordered correlation functions of an interacting theory.

<a id="s-12-5"></a>

## 12.5 The LSZ Theorem

<sup>[▶ 46:20](https://www.youtube.com/watch?v=m4salGLUIBg&t=2780s)</sup>

Earlier we mentioned the LSZ theorem (Lehmann, Symanzik and Zimmermann), which says that the scattering amplitude can be obtained from the time-ordered correlation functions. We now go back to it and say how.

**12.5.1 The On-Shell Limit**

The basic idea is the following. Take the $`n`$-point function $`G_{n} ( p_{1} , \ldots , p_{n} )`$ with its $`n`$ external momenta. As emphasized, each $`p_{i}`$ is general. But now suppose we take all the $`p_{i}`$ to be on-shell:

<a id="eq-12.10"></a>

```math
p_{i}^{2} \to - m^{2} . \qquad \text{(12.10)}
```

This is very reasonable to expect. When we scatter particles, the initial particles can be considered as free particles, and so can the final particles; and the momentum of a free particle satisfies the on-shell condition. So to relate $`G_{n}`$ to a scattering amplitude we need to take the external momenta on-shell.

The on-shell condition has two solutions for each $`p_{i}`$:

<a id="eq-12.11"></a>

```math
p_{i}^{0} = \pm \omega_{\vec{p}_{i}} , \qquad \omega_{\vec{p}_{i}} = \sqrt{m^{2} + \vec{p}_{i}^{\, 2}} , \qquad \text{(12.11)}
```

in the notation used before: $`\vec{p}_{i}`$ is the spatial part of $`p_{i}`$. The rule is the following. For $`m`$ of the momenta, say $`p_{1} , \ldots , p_{m}`$, we take the negative root, and for the rest, $`p_{m + 1} , \ldots , p_{n}`$, we take the positive root:

<a id="eq-12.12"></a>

```math
\begin{aligned} p_{1} , \ldots , p_{m} : \quad & p_{\alpha}^{0} \to - \omega_{\vec{p}_{\alpha}} , \qquad \alpha = 1 , \ldots , m , \\ p_{m + 1} , \ldots , p_{n} : \quad & p_{\beta}^{0} \to + \omega_{\vec{p}_{\beta}} , \qquad \beta = m + 1 , \ldots , n . \end{aligned} \qquad \text{(12.12)}
```

**12.5.2 The Theorem**

<sup>[▶ 50:44](https://www.youtube.com/watch?v=m4salGLUIBg&t=3044s)</sup>

The LSZ theorem says that **under this on-shell limit** (it is a limit: we do not put the momenta exactly on-shell but let them approach it, and the formula shows why) the momentum space correlation function approaches the following quantity:

<a id="eq-12.13"></a>

```math
( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} ) \, G_{n} ( p_{1} , \ldots , p_{n} ) \; \to \; \prod_{i = 1}^{n} \frac{- i \sqrt{Z}}{p_{i}^{2} + m^{2} - i \epsilon} \; \times \; \langle p_{m + 1} , \ldots , p_{n} , + \infty \, | \, {- p_{1}} , \ldots , {- p_{m}} , - \infty \rangle . \qquad \text{(12.13)}
```

Here $`Z`$ is just some constant, which we do not need to worry about now. There is one factor for each external momentum. The last factor is

<a id="eq-12.14"></a>

```math
\begin{aligned} & \langle p_{m + 1} , \ldots , p_{n} , + \infty \, | \, {- p_{1}} , \ldots , {- p_{m}} , - \infty \rangle \\ & \quad = \text{amplitude for } \underbrace{\{ - p_{1} , \ldots , - p_{m} \}}_{\alpha} \text{ at } t = - \infty \text{ transitioning to } \underbrace{\{ p_{m + 1} , \ldots , p_{n} \}}_{\beta} \text{ at } t = + \infty . \end{aligned} \qquad \text{(12.14)}
```

It is the amplitude for particles with the initial momenta $`- p_{1} , \ldots , - p_{m}`$ to go into particles with the final momenta $`p_{m + 1} , \ldots , p_{n}`$. So whether we choose the negative root or the positive root for a momentum decides whether it belongs to the initial state or to the final state of the scattering.

Remember the object we defined before. Because of translation symmetry, [(12.14)](#eq-12.14) conserves energy and momentum, so we can extract a delta function, and what multiplies it is the quantity we called the scattering amplitude from $`\alpha`$ to $`\beta`$, where $`\alpha`$ denotes the initial state and $`\beta`$ the final state:

<a id="eq-12.15"></a>

```math
\langle p_{m + 1} , \ldots , p_{n} , + \infty \, | \, {- p_{1}} , \ldots , {- p_{m}} , - \infty \rangle = ( 2 \pi )^{4} \delta^{( 4 )} ( p_{1} + \cdots + p_{n} ) \, M_{\alpha \to \beta} . \qquad \text{(12.15)}
```

Inserting this into [(12.13)](#eq-12.13), the delta functions cancel on the two sides, and we find the statement of the LSZ theorem:

<a id="eq-12.16"></a>

```math
G_{n} ( p_{1} , \ldots , p_{n} ) \; \to \; \prod_{i} \frac{- i \sqrt{Z}}{p_{i}^{2} + m^{2} - i \epsilon} \; M_{\alpha \to \beta} . \qquad \text{(12.16)}
```

So the scattering amplitude is obtained from $`G_{n}`$ by removing these factors. Now observe that, up to the factor of $`Z`$, they are precisely the propagators of the external legs. In other words, $`M_{\alpha \to \beta}`$ corresponds to taking $`G_{n}`$ and getting rid of all the external propagators. Here we only state the theorem, and we will use it; its derivation is a little bit complicated.

> [!NOTE]
> **Note by Claude.** Two factors of $`i`$. (1) On the board the factor for each leg in [(12.13)](#eq-12.13) and [(12.16)](#eq-12.16) is written $`\sqrt{Z} / ( p_{i}^{2} + m^{2} - i \epsilon )`$, without the $`- i`$. The propagator of this course is $`- i / ( p^{2} + m^{2} - i \epsilon )`$ (see the [problem set 7 solutions](52-problem-set-7-solutions.md)), and what is said next, that the factors are the propagators of the external legs and that $`M_{\alpha \to \beta}`$ is the sum of the truncated diagrams, holds with the $`- i`$ included; so it is included here. In the examples of [Section 12.6](#s-12-6), $`n = 4`$ and $`( - i )^{4} = 1`$, so they are the same either way. (2) In lecture 7 ([notes](10a-lecture-7-notes.md), equation (7.20)) the amplitude was defined with an explicit $`i`$ in front of $`( 2 \pi )^{4} \delta^{( 4 )} M_{\alpha \to \beta}`$; [(12.15)](#eq-12.15) is as on the board, without it. The $`M_{\alpha \to \beta}`$ of this lecture, which is $`- i \lambda`$ at lowest order, is therefore $`i`$ times that of (7.20). The factor drops out of $`| M_{\alpha \to \beta} |^{2}`$.

**12.5.3 In Words**

<sup>[▶ 59:20](https://www.youtube.com/watch?v=m4salGLUIBg&t=3560s)</sup>

To obtain $`M_{\alpha \to \beta}`$, with $`n`$ the total number of initial and final particles:

(a) take $`G_{n} ( p_{1} , \ldots , p_{n} )`$;

(b) take the $`p_{i}`$ on-shell: for the initial momenta the negative root, for the final momenta the positive root;

(c) truncate all the propagators associated with external legs.

Step (c) is the division by the factors of [(12.16)](#eq-12.16), up to the factor of $`Z`$, which only gives a constant and which we do not worry about for now. [(12.16)](#eq-12.16) is a mathematical statement that can be proved, and (a) to (c) is the rule that follows from it. In one sentence:

<a id="eq-12.17"></a>

```math
\text{scattering amplitude} = \text{sum over all truncated diagrams with external momenta on-shell} . \qquad \text{(12.17)}
```

Most of this is intuitive. We take the Green function with its external legs and imagine that the external legs correspond to the initial and final particles; then it is very reasonable to put them on-shell, because they are physical particles. And how the particles propagate to the place of the scattering should not matter for the scattering process; the external propagators tell us only that, so they are removed. The only thing that may be unintuitive is the choice of sign: why the negative root for the initial momenta and the positive root for the final ones. This is explained at the beginning of the next lecture.

From the questions: "truncate" means that we simply do not include the external propagators, as the examples show.

<a id="s-12-6"></a>

## 12.6 Examples

<sup>[▶ 1:05:30](https://www.youtube.com/watch?v=m4salGLUIBg&t=3930s)</sup>

**12.6.1 Scattering of Two Particles into Two**

Following the convention above, the initial particles have momenta $`- p_{1}`$ and $`- p_{2}`$ and the final particles $`p_{3}`$ and $`p_{4}`$. Since for $`p_{1}`$ and $`p_{2}`$ we take the negative root, $`- p_{1}`$ and $`- p_{2}`$ have positive energy; all four particles have positive energy. The amplitude, drawn on the board as a blob with two lines coming in and two going out (Figure 12.5), is the truncated four-point function

<a id="eq-12.18"></a>

```math
G_{4}^{\text{(trun)}} ( p_{1} , \ldots , p_{4} ) , \qquad p_{1}^{0} , p_{2}^{0} \to - \omega_{\vec{p}} , \quad p_{3}^{0} , p_{4}^{0} \to + \omega_{\vec{p}} \qquad \text{(12.18)}
```

(each $`\omega_{\vec{p}}`$ with the spatial momentum of its own particle).

![Figure 12.5](images/notes-lec12-fig5.svg)

_Figure 12.5: The amplitude for two particles going into two (board at ▶ 1:07:32)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:07:32](images/notes-lec12-fig5.png)

</details>

Look at the leading order. The diagrams of the free theory do not contribute to this process: there is no interaction in them, the particles just propagate. The lowest diagram is the vertex with four legs (Figure 12.6, first diagram). According to the Feynman rules, the vertex gives a factor $`- i \lambda`$. For the Green function we would also have to include the four propagators. But we are told to truncate, and all the propagators here are external, so we do not include them. The answer is simple: the leading contribution to the scattering of these four particles is just $`- i \lambda`$,

<a id="eq-12.19"></a>

```math
G_{4}^{\text{(trun)}} ( p_{1} , \ldots , p_{4} ) = - i \lambda + \mathcal{O} ( \lambda^{2} ) . \qquad \text{(12.19)}
```

![Figure 12.6](images/notes-lec12-fig6.svg)

_Figure 12.6: The lowest order diagram for the scattering of two particles into two, and its value. The second diagram, of two separate lines (the right one with a loop on it, as the board draws it), was added during remark 1 of Section 12.7 (board at ▶ 1:14:14)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:14:14](images/notes-lec12-fig6.png)

</details>

From the questions: the diagram in which one particle just propagates and the other line has a loop is not considered, because it does not correspond to scattering. There is no interaction between the two particles; the diagram factorizes, and each particle goes straight into another one, which by definition has to be the same as the one that came in. In the vertex diagram, two particles interact and go into two other particles. This point is taken up in [Section 12.7](#s-12-7).

**12.6.2 Decay of One Particle into Three**

<sup>[▶ 1:10:12](https://www.youtube.com/watch?v=m4salGLUIBg&t=4212s)</sup>

Another possibility is the decay of a particle into three other particles. Again we take $`G_{4}`$, now with the initial momentum $`- p_{1}`$ and the final momenta $`p_{2} , p_{3} , p_{4}`$: for $`p_{1}`$ we take the negative root and for $`p_{2} , p_{3} , p_{4}`$ the positive root (Figure 12.7),

<a id="eq-12.20"></a>

```math
G_{4}^{\text{(trun)}} ( p_{1} , \ldots , p_{4} ) , \qquad p_{1}^{0} = - \omega , \quad p_{2 , 3 , 4}^{0} = + \omega . \qquad \text{(12.20)}
```

The leading nontrivial term is again the vertex, now with $`- p_{1}`$ coming in and $`p_{2} , p_{3} , p_{4}`$ going out, and since the external legs are not included, it is again

<a id="eq-12.21"></a>

```math
G_{4}^{\text{(trun)}} ( p_{1} , \ldots , p_{4} ) = - i \lambda + \cdots . \qquad \text{(12.21)}
```

![Figure 12.7](images/notes-lec12-fig7.svg)

_Figure 12.7: A single particle going into three: the blob, the roots chosen, and the lowest order diagram (board at ▶ 1:11:30)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:11:30](images/notes-lec12-fig7.png)

</details>

> [!NOTE]
> **Note by Claude.** A student asked whether any conservation law of the $`\phi^{4}`$ theory prevents this process, and the answer given was no. That is so for the diagram and its value $`- i \lambda`$. But with all four particles of the same mass $`m > 0`$ the process cannot actually take place: in the rest frame of the initial particle the energy is $`m`$, while three final particles have at least $`3 m`$, so the delta function of [(12.15)](#eq-12.15) is never satisfied. The example shows how the rule works when one momentum is given the negative root. A decay that can happen needs a heavier particle, as $`\chi \to \phi + \bar{\phi}`$ in [problem set 7](51-problem-set-7.md), problem 2(d).

<a id="s-12-7"></a>

## 12.7 Remarks

<sup>[▶ 1:12:00](https://www.youtube.com/watch?v=m4salGLUIBg&t=4320s)</sup>

**1) Disconnected diagrams factorize into sub-scattering processes of lower orders.** When we calculated the amplitudes to leading order, we included only connected diagrams. In the scattering of two particles into two there is, for example, also the diagram of Figure 12.6 with two separate lines. But in it $`- p_{1}`$ separately goes to $`p_{3}`$, and $`- p_{2}`$ separately goes to $`p_{4}`$; nothing really happens.

In general, consider a scattering with some number of initial particles and some number of final particles. A disconnected diagram means a situation in which one sub-diagram takes some subset of the particles into some subset, and another takes the rest into the rest. For example, a scattering of three particles into three factorizes into a scattering of two into two, times one particle that just goes into another particle (Figure 12.8).

![Figure 12.8](images/notes-lec12-fig8.svg)

_Figure 12.8: A disconnected contribution to the scattering of three particles into three is a product: two particles into two, times one particle into one (board at ▶ 1:15:02)._

<details>
<summary>The board (the figure is redrawn from it by Claude)</summary>

![Board at 1:15:02](images/notes-lec12-fig8.png)

</details>

Such contributions can already be understood in terms of lower order processes. When we define the scattering amplitude, we do not include them: **we are only interested in processes involving all the participating particles.**

**2) Diagrams with a loop on an external leg do not contribute.** We truncate all the external propagators. Take the diagram of the vertex with a loop on one of its external legs (the last diagram drawn in Figure 12.4, lower right). After the external legs are truncated, it is no different from the vertex alone, so it is not counted separately. Such a diagram corresponds to some other process happening to one particular particle while it propagates to infinity; when we truncate the external legs, that is not included.

Together, 1) and 2) mean that for the scattering amplitude we **can forget anything happening to the external legs**. Complicated things can happen on the external legs, but they do not matter. To summarize:

<a id="eq-12.22"></a>

```math
M_{\alpha \to \beta} = \text{sum over all truncated, connected, on-shell diagrams} . \qquad \text{(12.22)}
```

"Truncated" means that all the external legs are truncated; "connected", because we want all the particles to participate; "on-shell", that the external particles are on-shell. This is a simplification compared with calculating the general correlation functions.

There are two more remarks, for which there was no time: one concerns the choice of sign (why the initial momenta correspond to the negative root and the final ones to the positive root), the other the factor of $`Z`$. We talk about them at the beginning of the next lecture. After that we are done with the general formulation of interacting theories: we are equipped to calculate, in perturbation theory, any amplitude in any interacting theory. But in order to calculate anything useful, we first have to learn how to treat fermions and how to treat photons. Starting next lecture we discuss how to introduce fermions, after that photons, and then we can talk about QED: how photons interact with electrons.

---

[← Lecture 11 Notes](14a-lecture-11-notes.md) · [Contents](00-contents.md) · [Lecture 12: transcript](15-lecture-12-more-on-perturbation-theory-and-feynman-diagrams.md) · [Lecture 13 Notes →](16a-lecture-13-notes.md)
